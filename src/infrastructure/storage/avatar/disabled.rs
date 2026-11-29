use crate::domain::{
    contracts::storage::{AvatarStorage, StorageFuture},
    models::{AppContext, StorageError},
};

/// Stands in when object storage is not configured.
///
/// A deployment without MinIO is a supported state, not a broken one: the API
/// serves everything except avatars. Reporting that through the same trait keeps
/// the branch in one place — callers ask `configured()` and get a plain answer,
/// instead of matching on an `Option<Arc<dyn …>>` at every call site.
///
/// Every operation answers `NotConfigured`, which presentation turns into "avatars
/// are not available" rather than a 500 that reads like an outage.
pub struct DisabledAvatarStorage;

impl AvatarStorage for DisabledAvatarStorage {
    fn configured(&self) -> bool {
        false
    }

    fn store<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a str,
        _: Vec<u8>,
        _: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async { Err(StorageError::NotConfigured) })
    }

    fn remove<'a>(&'a self, _: &'a AppContext, _: &'a str) -> StorageFuture<'a, ()> {
        Box::pin(async { Err(StorageError::NotConfigured) })
    }

    fn presigned_url<'a>(&'a self, _: &'a AppContext, _: &'a str) -> StorageFuture<'a, String> {
        Box::pin(async { Err(StorageError::NotConfigured) })
    }
}
