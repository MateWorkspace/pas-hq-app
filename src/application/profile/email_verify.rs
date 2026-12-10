use std::{sync::Arc, time::Duration};

use chrono::{Duration as ChronoDuration, Utc};

use crate::domain::{
    contracts::{
        caching::{EmailVerificationCache, EmailVerificationState},
        messaging::EmailVerificationMailer,
        repository::{
            base_auth::BaseAuthRepository,
            email_verification::{
                CreateArgs as EmailVerificationCreateArgs, EmailVerificationRepository,
            },
        },
        utility::{Logger, Otp},
        validator::EmailVerificationValidator,
    },
    models::{
        AppContext, EmailVerificationError, RepositoryError, UsecaseError, ValidatorError,
        entity::BaseAuth, logger::Meta,
    },
    usecases::{
        UsecaseFuture,
        profile::email_verify::{EmailVerificationChallenge, ManageEmailVerification, VerifyEmail},
    },
};

/// A six-digit code is only safe when guessing is bounded.
const MAX_ATTEMPTS: i32 = 5;

/// Self-service email verification for the signed-in account.
pub struct EmailVerificationManagement {
    base_auths: Arc<dyn BaseAuthRepository>,
    email_verifications: Arc<dyn EmailVerificationRepository>,
    mailer: Arc<dyn EmailVerificationMailer>,
    otp: Arc<dyn Otp>,
    cache: Arc<dyn EmailVerificationCache>,
    validator: Arc<dyn EmailVerificationValidator>,
    logger: Arc<dyn Logger>,
    expiry: Duration,
    resend_after: Duration,
}

impl EmailVerificationManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        base_auths: Arc<dyn BaseAuthRepository>,
        email_verifications: Arc<dyn EmailVerificationRepository>,
        mailer: Arc<dyn EmailVerificationMailer>,
        otp: Arc<dyn Otp>,
        cache: Arc<dyn EmailVerificationCache>,
        validator: Arc<dyn EmailVerificationValidator>,
        logger: Arc<dyn Logger>,
        expiry: Duration,
        resend_after: Duration,
    ) -> Self {
        Self {
            base_auths,
            email_verifications,
            mailer,
            otp,
            cache,
            validator,
            logger,
            expiry,
            resend_after,
        }
    }

    fn actor(&self, context: &AppContext, tag: &str) -> Result<i64, UsecaseError> {
        context.actor_id().ok_or_else(|| {
            self.logger.error(
                context,
                tag,
                "email verification was requested without an authenticated actor",
                None,
            );
            UsecaseError::Unauthorized
        })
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

    async fn credentials(
        &self,
        context: &AppContext,
        user_id: i64,
        tag: &str,
    ) -> Result<BaseAuth, UsecaseError> {
        match self
            .base_auths
            .find_by_user_id(context, None, user_id)
            .await
        {
            Ok(Some(auth)) => Ok(auth),
            Ok(None) => {
                self.logger.error(
                    context,
                    tag,
                    "the signed-in account has no credential record",
                    Some(&Meta::from([("user_id".into(), user_id.into())])),
                );
                Err(UsecaseError::Repository(RepositoryError::BaseAuthNotFound))
            }
            Err(error) => {
                self.log_repository_error(context, tag, &error);
                Err(UsecaseError::Repository(error))
            }
        }
    }

    fn expiry_delta(&self) -> ChronoDuration {
        ChronoDuration::seconds(i64::try_from(self.expiry.as_secs()).unwrap_or(i64::MAX))
    }

    fn resend_delta(&self) -> ChronoDuration {
        ChronoDuration::seconds(i64::try_from(self.resend_after.as_secs()).unwrap_or(i64::MAX))
    }
}

impl ManageEmailVerification for EmailVerificationManagement {
    fn send_email_verification<'a>(
        &'a self,
        context: &'a AppContext,
    ) -> UsecaseFuture<'a, EmailVerificationChallenge> {
        Box::pin(async move {
            let tag = "application/profile/email_verify/send";
            let user_id = self.actor(context, tag)?;

            if !self.mailer.is_configured() {
                return Err(UsecaseError::EmailVerification(
                    EmailVerificationError::NotConfigured,
                ));
            }

            let auth = self.credentials(context, user_id, tag).await?;
            let email = match auth.email.clone() {
                Some(email) => email,
                None => {
                    return Err(UsecaseError::EmailVerification(
                        EmailVerificationError::EmailMissing,
                    ));
                }
            };
            if auth.is_email_verified {
                return Err(UsecaseError::EmailVerification(
                    EmailVerificationError::AlreadyVerified,
                ));
            }

            let now = Utc::now();
            match self
                .email_verifications
                .find_by_user(context, None, user_id)
                .await
            {
                Ok(Some(existing)) => {
                    let next_send = existing.sent_at + self.resend_delta();
                    if next_send > now {
                        return Err(UsecaseError::EmailVerification(
                            EmailVerificationError::ResendTooSoon {
                                retry_after_seconds: (next_send - now).num_seconds().max(1) as u64,
                            },
                        ));
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    self.log_repository_error(context, tag, &error);
                    return Err(UsecaseError::Repository(error));
                }
            }

            let generated = self.otp.generate().map_err(|error| {
                self.logger.error(
                    context,
                    tag,
                    "email verification code generation failed",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
                UsecaseError::EmailVerification(error)
            })?;
            let expires_at = now + self.expiry_delta();

            if let Err(error) = self
                .email_verifications
                .upsert(
                    context,
                    None,
                    EmailVerificationCreateArgs {
                        user_id,
                        otp_hash: generated.hash.clone(),
                        session_id: generated.session_id.clone(),
                        expires_at,
                        sent_at: now,
                    },
                )
                .await
            {
                self.log_repository_error(context, tag, &error);
                return Err(UsecaseError::Repository(error));
            }

            if let Err(error) = self
                .mailer
                .send_code(context, &email, &generated.code, self.expiry)
                .await
            {
                // Do not leave a usable challenge behind when no email arrived.
                if let Err(clear_error) = self
                    .email_verifications
                    .delete_by_user(context, None, user_id)
                    .await
                {
                    self.log_repository_error(context, tag, &clear_error);
                }
                self.cache.remove(context, user_id).await;
                self.logger.error(
                    context,
                    tag,
                    "verification email delivery failed and the challenge was discarded",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
                return Err(UsecaseError::EmailVerification(error));
            }

            self.cache
                .set(
                    context,
                    user_id,
                    &EmailVerificationState {
                        session_id: generated.session_id.clone(),
                        hashed_code: generated.hash,
                        expires_at,
                        sent_at: now,
                        attempts: 0,
                    },
                )
                .await;

            let meta = Meta::from([
                ("user_id".into(), user_id.into()),
                ("expires_in_seconds".into(), self.expiry.as_secs().into()),
            ]);
            self.logger
                .info(context, tag, "email verification code sent", Some(&meta));

            Ok(EmailVerificationChallenge {
                email,
                session_id: generated.session_id,
                expires_at,
                expires_in_seconds: self.expiry.as_secs(),
                resend_after_seconds: self.resend_after.as_secs(),
            })
        })
    }

    fn verify_email<'a>(
        &'a self,
        context: &'a AppContext,
        input: VerifyEmail,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            let tag = "application/profile/email_verify/verify";
            let user_id = self.actor(context, tag)?;

            if let Err(error) = self.validator.otp(context, &input.otp) {
                self.log_validation_error(context, tag, &error);
                return Err(UsecaseError::Validation(error));
            }

            let auth = self.credentials(context, user_id, tag).await?;
            if auth.is_email_verified {
                return Err(UsecaseError::EmailVerification(
                    EmailVerificationError::AlreadyVerified,
                ));
            }

            let verification = match self
                .email_verifications
                .find_by_session(context, None, &input.session_id)
                .await
            {
                Ok(Some(verification)) => verification,
                Ok(None) => {
                    return Err(UsecaseError::EmailVerification(
                        EmailVerificationError::NotRequested,
                    ));
                }
                Err(error) => {
                    self.log_repository_error(context, tag, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            if verification.user_id != user_id {
                return Err(UsecaseError::EmailVerification(
                    EmailVerificationError::NotRequested,
                ));
            }

            let now = Utc::now();
            let cached = self.cache.get(context, user_id).await;
            let mut expires_at = verification.expires_at;
            let mut hashed_code = verification.otp_hash;
            if let Some(cached) = cached.filter(|state| state.session_id == input.session_id) {
                // The cache may only shorten or repeat what the database already
                // names; a stale session never reaches this branch.
                expires_at = cached.expires_at;
                hashed_code = cached.hashed_code;
            }

            if expires_at <= now {
                return Err(UsecaseError::EmailVerification(
                    EmailVerificationError::Expired,
                ));
            }

            let candidate = self.otp.hash(&input.otp).map_err(|error| {
                self.logger.error(
                    context,
                    tag,
                    "email verification code hashing failed",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
                UsecaseError::EmailVerification(error)
            })?;

            if candidate != hashed_code {
                let attempts = match self
                    .email_verifications
                    .record_failure(context, None, verification.id)
                    .await
                {
                    Ok(attempts) => attempts,
                    Err(error) => {
                        self.log_repository_error(context, tag, &error);
                        return Err(UsecaseError::Repository(error));
                    }
                };

                if attempts >= MAX_ATTEMPTS {
                    if let Err(error) = self
                        .email_verifications
                        .delete_by_session(context, None, &input.session_id)
                        .await
                    {
                        self.log_repository_error(context, tag, &error);
                    }
                    self.cache.remove(context, user_id).await;
                    self.logger.warn(
                        context,
                        tag,
                        "email verification code discarded after too many failures",
                        Some(&Meta::from([("user_id".into(), user_id.into())])),
                    );
                    return Err(UsecaseError::EmailVerification(
                        EmailVerificationError::AttemptsExceeded,
                    ));
                }

                return Err(UsecaseError::EmailVerification(
                    EmailVerificationError::InvalidCode,
                ));
            }

            if let Err(error) = self
                .base_auths
                .mark_email_verified(context, None, auth.id, Some(user_id))
                .await
            {
                self.log_repository_error(context, tag, &error);
                return Err(UsecaseError::Repository(error));
            }
            if let Err(error) = self
                .email_verifications
                .delete_by_session(context, None, &input.session_id)
                .await
            {
                self.log_repository_error(context, tag, &error);
                return Err(UsecaseError::Repository(error));
            }
            self.cache.remove(context, user_id).await;

            let meta = Meta::from([("user_id".into(), user_id.into())]);
            self.logger
                .info(context, tag, "email address verified", Some(&meta));

            Ok(())
        })
    }
}
