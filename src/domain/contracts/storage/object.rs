use crate::domain::models::AppContext;

use super::StorageFuture;

/// What an object is, and therefore which folder it lives in.
///
/// The scope crosses the contract rather than a folder name: the application names
/// the kind of thing it is storing, and the adapter resolves that to whatever prefix
/// the deployment configured. Storage layout stays out of the application layer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectScope {
    /// A user's profile picture.
    Avatar,
    /// A picture of a product or of one of its SKUs.
    ProductImage,
}

/// Objects in a bucket: put bytes, remove them, and sign a URL that reads them back.
pub trait ObjectStorage: Send + Sync {
    /// True when object storage was configured at startup.
    fn configured(&self) -> bool;

    /// Store an object under `key`, replacing whatever was there.
    fn store<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
        content: Vec<u8>,
        content_type: &'a str,
    ) -> StorageFuture<'a, ()>;

    /// Remove an object.
    fn remove<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, ()>;

    /// A short-lived URL that renders `key`.
    fn presigned_url<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, String>;
}
