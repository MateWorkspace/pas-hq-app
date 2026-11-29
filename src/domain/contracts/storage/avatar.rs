use crate::domain::models::AppContext;

use super::StorageFuture;

/// User avatars in object storage.
pub trait AvatarStorage: Send + Sync {
    /// True when object storage was configured at startup.
    fn configured(&self) -> bool;

    /// Store an object under `key`, replacing whatever was there.
    fn store<'a>(
        &'a self,
        context: &'a AppContext,
        key: &'a str,
        content: Vec<u8>,
        content_type: &'a str,
    ) -> StorageFuture<'a, ()>;

    /// Remove an object.
    fn remove<'a>(&'a self, context: &'a AppContext, key: &'a str) -> StorageFuture<'a, ()>;

    /// A short-lived URL that renders `key`.
    fn presigned_url<'a>(
        &'a self,
        context: &'a AppContext,
        key: &'a str,
    ) -> StorageFuture<'a, String>;
}
