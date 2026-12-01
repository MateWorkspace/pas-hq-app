use std::sync::Arc;

use crate::domain::{
    contracts::{
        repository::user::{UpdateArgs, UserRepository},
        storage::{ObjectScope, ObjectStorage},
        utility::Logger,
    },
    models::{
        AppContext, RepositoryError, StorageError, UsecaseError, entity::User, logger::Meta,
        storage::avatar_key,
    },
    usecases::{
        UsecaseFuture,
        profile::avatar::{AvatarResult, ManageAvatar, UploadAvatar},
    },
};

/// The largest avatar accepted, after decoding.
///
/// Bytes from the wire are not the same as a decoded image, so the limit is
/// enforced on the input the caller supplies and the dimensions are checked
/// separately: a 200 KB file can still decode to a 20000 × 20000 image.
const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;

/// The largest edge an avatar may have. Anything past this is refused rather than
/// resized here: the browser already produces a 512 px square, and a server-side
/// resize would be a decoder doing work an attacker gets to choose.
const MAX_AVATAR_EDGE: u32 = 4096;

/// A signed-in user's avatar.
///
/// The user's own row holds the object key; the bytes live in object storage. Both
/// must agree, so a replacement writes the new object first and then points the row
/// at it — a failed write leaves the old avatar intact instead of leaving the
/// account with no picture at all.
pub struct AvatarManagement {
    users: Arc<dyn UserRepository>,
    storage: Arc<dyn ObjectStorage>,
    logger: Arc<dyn Logger>,
}

impl AvatarManagement {
    pub fn new(
        users: Arc<dyn UserRepository>,
        storage: Arc<dyn ObjectStorage>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            users,
            storage,
            logger,
        }
    }

    fn actor(&self, context: &AppContext, tag: &str) -> Result<i64, UsecaseError> {
        match context.actor_id() {
            Some(id) => Ok(id),
            None => {
                self.logger.error(
                    context,
                    tag,
                    "avatar operation rejected because the context has no authenticated claims",
                    None,
                );
                Err(UsecaseError::Unauthorized)
            }
        }
    }

    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    async fn find_own_user(
        &self,
        context: &AppContext,
        user_id: i64,
        tag: &str,
    ) -> Result<User, UsecaseError> {
        match self.users.find_by_id(context, None, user_id).await {
            Ok(Some(user)) => Ok(user),
            Ok(None) => {
                self.logger.error(
                    context,
                    tag,
                    "the signed-in user's record was not found",
                    Some(&Meta::from([("user_id".into(), user_id.into())])),
                );
                Err(UsecaseError::Repository(RepositoryError::UserNotFound))
            }
            Err(error) => {
                self.log_repository_error(context, tag, &error);
                Err(UsecaseError::Repository(error))
            }
        }
    }

    /// Point the account at `avatar_path`, or at nothing when `None`.
    async fn set_avatar_path(
        &self,
        context: &AppContext,
        user_id: i64,
        avatar_path: Option<String>,
        tag: &str,
    ) -> Result<(), UsecaseError> {
        match self
            .users
            .update(
                context,
                None,
                user_id,
                UpdateArgs {
                    role_id: None,
                    name: None,
                    bio: None,
                    avatar_path: avatar_path.clone(),
                    // Removing an avatar must write NULL, and `None` alone would be
                    // read as "leave it" by the repository.
                    clear_avatar_path: avatar_path.is_none(),
                    is_active: None,
                    suspended_until: None,
                    clear_suspended_until: false,
                    updated_by: Some(user_id),
                },
            )
            .await
        {
            Ok(_) => Ok(()),
            Err(error) => {
                self.log_repository_error(context, tag, &error);
                Err(UsecaseError::Repository(error))
            }
        }
    }

    /// The extension for a decoded image, or the reason it is not one we accept.
    ///
    /// Derived from the decoded bytes rather than the reported MIME type: a caller
    /// controls what it claims, and the extension becomes part of an object key.
    fn validated_extension(input: &UploadAvatar) -> Result<&'static str, UsecaseError> {
        if input.content.is_empty() || input.content.len() > MAX_AVATAR_BYTES {
            return Err(UsecaseError::Storage(StorageError::WriteFailed));
        }

        let format = image::guess_format(&input.content)
            .map_err(|_| UsecaseError::Storage(StorageError::WriteFailed))?;

        let extension = match format {
            image::ImageFormat::Jpeg => "jpg",
            image::ImageFormat::Png => "png",
            _ => return Err(UsecaseError::Storage(StorageError::WriteFailed)),
        };

        // A header alone is cheap to forge; decoding the dimensions proves the body
        // is an image at all, and refuses a decompression bomb before it is stored.
        let dimensions =
            image::ImageReader::with_format(std::io::Cursor::new(&input.content), format)
                .into_dimensions()
                .map_err(|_| UsecaseError::Storage(StorageError::WriteFailed))?;
        if dimensions.0 == 0
            || dimensions.1 == 0
            || dimensions.0 > MAX_AVATAR_EDGE
            || dimensions.1 > MAX_AVATAR_EDGE
        {
            return Err(UsecaseError::Storage(StorageError::WriteFailed));
        }

        Ok(extension)
    }
}

impl ManageAvatar for AvatarManagement {
    fn upload_avatar<'a>(
        &'a self,
        context: &'a AppContext,
        input: UploadAvatar,
    ) -> UsecaseFuture<'a, AvatarResult> {
        Box::pin(async move {
            let user_id = self.actor(context, "application/profile/avatar/upload")?;

            if !self.storage.configured() {
                return Err(UsecaseError::Storage(StorageError::NotConfigured));
            }

            let extension = Self::validated_extension(&input)?;
            let content_type = match extension {
                "png" => "image/png",
                _ => "image/jpeg",
            };

            let object_key = avatar_key(extension);

            // The object first: a row pointing at a missing object renders as a
            // broken image, which is worse than an old picture that still works.
            self.storage
                .store(
                    context,
                    ObjectScope::Avatar,
                    &object_key,
                    input.content,
                    content_type,
                )
                .await?;

            let previous = self
                .find_own_user(context, user_id, "application/profile/avatar/upload")
                .await?
                .avatar_path;

            self.set_avatar_path(
                context,
                user_id,
                Some(object_key.clone()),
                "application/profile/avatar/upload",
            )
            .await?;

            if let Some(previous) = previous.filter(|previous| previous != &object_key) {
                // Best effort: the account already shows the new picture, and a
                // leftover object is a cleanup problem, not a failed upload.
                if let Err(error) = self
                    .storage
                    .remove(context, ObjectScope::Avatar, &previous)
                    .await
                {
                    self.logger.warn(
                        context,
                        "application/profile/avatar/upload",
                        "the replaced avatar object could not be removed",
                        Some(&Meta::from([
                            ("user_id".into(), user_id.into()),
                            ("error_code".into(), error.code().into()),
                        ])),
                    );
                }
            }

            let url = self
                .storage
                .presigned_url(context, ObjectScope::Avatar, &object_key)
                .await?;

            self.logger.info(
                context,
                "application/profile/avatar/upload",
                "avatar stored",
                Some(&Meta::from([("user_id".into(), user_id.into())])),
            );

            Ok(AvatarResult { url })
        })
    }

    fn remove_avatar<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            let user_id = self.actor(context, "application/profile/avatar/remove")?;

            if !self.storage.configured() {
                return Err(UsecaseError::Storage(StorageError::NotConfigured));
            }

            let previous = self
                .find_own_user(context, user_id, "application/profile/avatar/remove")
                .await?
                .avatar_path;

            // The row is cleared first: the intent is "this account has no avatar",
            // and that is satisfied even if the object lingers.
            self.set_avatar_path(context, user_id, None, "application/profile/avatar/remove")
                .await?;

            // An object that will not delete is a cleanup problem, not a failed
            // removal: the account no longer references it either way.
            if let Some(previous) = previous
                && let Err(error) = self
                    .storage
                    .remove(context, ObjectScope::Avatar, &previous)
                    .await
            {
                self.logger.warn(
                    context,
                    "application/profile/avatar/remove",
                    "the avatar object could not be removed",
                    Some(&Meta::from([
                        ("user_id".into(), user_id.into()),
                        ("error_code".into(), error.code().into()),
                    ])),
                );
            }

            self.logger.info(
                context,
                "application/profile/avatar/remove",
                "avatar removed",
                Some(&Meta::from([("user_id".into(), user_id.into())])),
            );

            Ok(())
        })
    }

    fn read_avatar_url<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, Option<String>> {
        Box::pin(async move {
            let user_id = self.actor(context, "application/profile/avatar/read")?;

            if !self.storage.configured() {
                return Ok(None);
            }

            let avatar_path = self
                .find_own_user(context, user_id, "application/profile/avatar/read")
                .await?
                .avatar_path;

            match avatar_path {
                None => Ok(None),
                Some(object_key) => match self
                    .storage
                    .presigned_url(context, ObjectScope::Avatar, &object_key)
                    .await
                {
                    Ok(url) => Ok(Some(url)),
                    Err(error) => {
                        // A missing URL must not break the profile page: the picture
                        // is decoration beside the account's real data.
                        self.logger.warn(
                            context,
                            "application/profile/avatar/read",
                            "avatar URL could not be presigned",
                            Some(&Meta::from([
                                ("user_id".into(), user_id.into()),
                                ("error_code".into(), error.code().into()),
                            ])),
                        );
                        Ok(None)
                    }
                },
            }
        })
    }
}
