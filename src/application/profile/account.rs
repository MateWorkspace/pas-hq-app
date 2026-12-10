use std::sync::Arc;

use crate::domain::{
    contracts::{
        caching::{ApiKeyClaimsCache, EmailVerificationCache, PasswordResetCache},
        repository::{
            api_key::ApiKeyRepository,
            base_auth::{BaseAuthRepository, UpdateArgs as BaseAuthUpdateArgs},
            email_verification::EmailVerificationRepository,
            password_reset::PasswordResetRepository,
            user::{UpdateArgs, UserRepository},
        },
        storage::{ObjectScope, ObjectStorage},
        utility::Logger,
        validator::{AuthValidator, UserValidator},
    },
    models::{AppContext, RepositoryError, UsecaseError, ValidatorError, logger::Meta},
    usecases::{
        UsecaseFuture,
        profile::account::{AccountDetail, ManageAccount, UpdateAccount},
    },
};

/// A signed-in user editing their own record.
///
/// The target user is always `context.actor_id()`; there is no permission guard
/// because the operation only touches the caller's own account.
///
/// Two records live behind this: the user row (name, bio, avatar key) and the
/// credential row (username, email, phone). They are edited through one request
/// because the account page presents one form, and a partial save would leave the
/// person unsure which half applied.
pub struct AccountManagement {
    users: Arc<dyn UserRepository>,
    base_auths: Arc<dyn BaseAuthRepository>,
    api_keys: Arc<dyn ApiKeyRepository>,
    api_key_cache: Arc<dyn ApiKeyClaimsCache>,
    email_verifications: Arc<dyn EmailVerificationRepository>,
    email_verification_cache: Arc<dyn EmailVerificationCache>,
    password_resets: Arc<dyn PasswordResetRepository>,
    password_reset_cache: Arc<dyn PasswordResetCache>,
    storage: Arc<dyn ObjectStorage>,
    validator: Arc<dyn UserValidator>,
    auth_validator: Arc<dyn AuthValidator>,
    logger: Arc<dyn Logger>,
}

impl AccountManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        users: Arc<dyn UserRepository>,
        base_auths: Arc<dyn BaseAuthRepository>,
        api_keys: Arc<dyn ApiKeyRepository>,
        api_key_cache: Arc<dyn ApiKeyClaimsCache>,
        email_verifications: Arc<dyn EmailVerificationRepository>,
        email_verification_cache: Arc<dyn EmailVerificationCache>,
        password_resets: Arc<dyn PasswordResetRepository>,
        password_reset_cache: Arc<dyn PasswordResetCache>,
        storage: Arc<dyn ObjectStorage>,
        validator: Arc<dyn UserValidator>,
        auth_validator: Arc<dyn AuthValidator>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            users,
            base_auths,
            api_keys,
            api_key_cache,
            email_verifications,
            email_verification_cache,
            password_resets,
            password_reset_cache,
            storage,
            validator,
            auth_validator,
            logger,
        }
    }

    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    fn log_validation_error(&self, context: &AppContext, tag: &str, error: &ValidatorError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    /// Drop the caller's cached key claims after a rename.
    ///
    /// A key resolves to its owner's name and role, so a renamed account must not
    /// keep authenticating under the old name until the cache expires.
    async fn invalidate_api_keys(&self, context: &AppContext, user_id: i64, tag: &str) {
        match self.api_keys.hashes_by_user(context, None, user_id).await {
            Ok(hashes) => {
                for hash in hashes {
                    self.api_key_cache.remove(context, &hash).await;
                }
            }
            Err(error) => {
                self.logger.warn(
                    context,
                    tag,
                    "cached api key claims could not be invalidated after an account change",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
            }
        }
    }

    fn actor(&self, context: &AppContext, tag: &str) -> Result<i64, UsecaseError> {
        match context.actor_id() {
            Some(id) => Ok(id),
            None => {
                self.logger.error(
                    context,
                    tag,
                    "profile operation rejected because the context has no authenticated claims",
                    None,
                );
                Err(UsecaseError::Unauthorized)
            }
        }
    }
}

impl ManageAccount for AccountManagement {
    fn get_account<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, AccountDetail> {
        Box::pin(async move {
            let user_id = self.actor(context, "application/profile/account/get")?;

            let user = match self.users.find_by_id(context, None, user_id).await {
                Ok(Some(user)) => user,
                Ok(None) => {
                    self.logger.error(
                        context,
                        "application/profile/account/get",
                        "the signed-in user's record was not found",
                        Some(&Meta::from([("user_id".into(), user_id.into())])),
                    );
                    return Err(UsecaseError::Repository(RepositoryError::UserNotFound));
                }
                Err(error) => {
                    self.log_repository_error(context, "application/profile/account/get", &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            let credentials = match self
                .base_auths
                .find_by_user_id(context, None, user_id)
                .await
            {
                Ok(credentials) => credentials,
                Err(error) => {
                    self.log_repository_error(context, "application/profile/account/get", &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            // A missing URL degrades to no picture rather than failing the page: the
            // avatar is decoration beside the account's real data.
            let avatar_url = match user.avatar_path.as_deref() {
                None => None,
                Some(_) if !self.storage.configured() => None,
                Some(key) => match self
                    .storage
                    .presigned_url(context, ObjectScope::Avatar, key)
                    .await
                {
                    Ok(url) => Some(url),
                    Err(error) => {
                        self.logger.warn(
                            context,
                            "application/profile/account/get",
                            "avatar URL could not be presigned",
                            Some(&Meta::from([("error_code".into(), error.code().into())])),
                        );
                        None
                    }
                },
            };

            Ok(AccountDetail {
                user,
                credentials,
                avatar_url,
            })
        })
    }

    fn update_account<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateAccount,
    ) -> UsecaseFuture<'a, AccountDetail> {
        Box::pin(async move {
            let user_id = self.actor(context, "application/profile/account/update")?;
            let renames = input.name.is_some();

            // Validate everything before writing anything: a rejected username after
            // the name was saved would leave a half-applied edit.
            if let Some(name) = &input.name
                && let Err(error) = self.validator.name(context, name)
            {
                self.log_validation_error(context, "application/profile/account/update", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Some(bio) = &input.bio
                && let Err(error) = self.validator.bio(context, bio)
            {
                self.log_validation_error(context, "application/profile/account/update", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Some(username) = &input.username
                && let Err(error) = self.auth_validator.username(context, username)
            {
                self.log_validation_error(context, "application/profile/account/update", &error);
                return Err(UsecaseError::Validation(error));
            }

            // The user row first: it holds the values the page renders first, and a
            // conflict on the credential row is reported rather than rolled back
            // silently.
            let user = match self
                .users
                .update(
                    context,
                    None,
                    user_id,
                    UpdateArgs {
                        role_id: None,
                        name: input.name,
                        bio: input.bio,
                        // Owned by the avatar usecase; never set through this path.
                        avatar_path: None,
                        clear_avatar_path: false,
                        is_active: None,
                        suspended_until: None,
                        clear_suspended_until: false,
                        updated_by: Some(user_id),
                    },
                )
                .await
            {
                Ok(user) => user,
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/profile/account/update",
                        &error,
                    );
                    return Err(UsecaseError::Repository(error));
                }
            };

            if renames {
                self.invalidate_api_keys(context, user_id, "application/profile/account/update")
                    .await;
            }

            let touches_credentials =
                input.username.is_some() || input.email.is_some() || input.phone.is_some();

            if touches_credentials {
                // An empty string clears the field; `None` leaves it alone.
                let clears = |value: &Option<String>| value.as_deref() == Some("");

                let auth = match self
                    .base_auths
                    .find_by_user_id(context, None, user_id)
                    .await
                {
                    Ok(Some(auth)) => auth,
                    Ok(None) => {
                        self.logger.error(
                            context,
                            "application/profile/account/update",
                            "credentials were not found for the signed-in user",
                            Some(&Meta::from([("user_id".into(), user_id.into())])),
                        );
                        return Err(UsecaseError::Repository(RepositoryError::BaseAuthNotFound));
                    }
                    Err(error) => {
                        self.log_repository_error(
                            context,
                            "application/profile/account/update",
                            &error,
                        );
                        return Err(UsecaseError::Repository(error));
                    }
                };

                // A new or cleared address starts unverified; saving the same
                // address keeps the existing verification.
                let email_changed = match &input.email {
                    None => false,
                    Some(value) if value.is_empty() => auth.email.is_some(),
                    Some(value) => auth.email.as_deref() != Some(value.as_str()),
                };
                let auth_id = auth.id;

                match self
                    .base_auths
                    .update(
                        context,
                        None,
                        auth_id,
                        BaseAuthUpdateArgs {
                            username: input.username,
                            password_hash: None,
                            email: input.email.clone().filter(|value| !value.is_empty()),
                            phone: input.phone.clone().filter(|value| !value.is_empty()),
                            clear_email: clears(&input.email),
                            clear_phone: clears(&input.phone),
                            is_email_verified: email_changed.then_some(false),
                            is_phone_verified: None,
                            updated_by: Some(user_id),
                        },
                    )
                    .await
                {
                    Ok(_) => {}
                    Err(error) => {
                        self.log_repository_error(
                            context,
                            "application/profile/account/update",
                            &error,
                        );
                        return Err(UsecaseError::Repository(error));
                    }
                }

                if email_changed {
                    match self
                        .email_verifications
                        .find_by_user(context, None, user_id)
                        .await
                    {
                        Ok(Some(_)) => {
                            if let Err(error) = self
                                .email_verifications
                                .delete_by_user(context, None, user_id)
                                .await
                            {
                                self.log_repository_error(
                                    context,
                                    "application/profile/account/update",
                                    &error,
                                );
                            }
                            self.email_verification_cache.remove(context, user_id).await;
                        }
                        Ok(None) => {
                            self.email_verification_cache.remove(context, user_id).await;
                        }
                        Err(error) => self.log_repository_error(
                            context,
                            "application/profile/account/update",
                            &error,
                        ),
                    }

                    match self
                        .password_resets
                        .find_by_user(context, None, user_id)
                        .await
                    {
                        Ok(Some(reset)) => {
                            if let Err(error) = self
                                .password_resets
                                .delete_by_user(context, None, user_id)
                                .await
                            {
                                self.log_repository_error(
                                    context,
                                    "application/profile/account/update",
                                    &error,
                                );
                            }
                            self.password_reset_cache
                                .remove(context, &reset.session_id)
                                .await;
                        }
                        Ok(None) => {}
                        Err(error) => self.log_repository_error(
                            context,
                            "application/profile/account/update",
                            &error,
                        ),
                    }
                }
            }

            let credentials = self
                .base_auths
                .find_by_user_id(context, None, user_id)
                .await
                .ok()
                .flatten();

            let avatar_url = match user.avatar_path.as_deref() {
                None => None,
                Some(_) if !self.storage.configured() => None,
                Some(key) => self
                    .storage
                    .presigned_url(context, ObjectScope::Avatar, key)
                    .await
                    .ok(),
            };

            self.logger.info(
                context,
                "application/profile/account/update",
                "account updated",
                Some(&Meta::from([("user_id".into(), user.id.into())])),
            );

            Ok(AccountDetail {
                user,
                credentials,
                avatar_url,
            })
        })
    }
}
