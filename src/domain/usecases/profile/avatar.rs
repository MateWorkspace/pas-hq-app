use crate::domain::models::AppContext;

use super::super::UsecaseFuture;

/// A signed-in user managing their own avatar.
pub trait ManageAvatar: Send + Sync {
    /// Store a picture and point the account at it.
    fn upload_avatar<'a>(
        &'a self,
        context: &'a AppContext,
        input: UploadAvatar,
    ) -> UsecaseFuture<'a, AvatarResult>;

    /// Remove the picture and clear the account's reference to it.
    fn remove_avatar<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, ()>;

    /// A short-lived URL for the caller's current avatar, when there is one.
    fn read_avatar_url<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, Option<String>>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UploadAvatar {
    /// Decoded image bytes.
    pub content: Vec<u8>,
    /// Reported MIME type; validated against the decoded format, not trusted.
    pub content_type: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AvatarResult {
    pub url: String,
}
