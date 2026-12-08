use crate::domain::models::AppContext;

use super::CacheFuture;

/// What a picture count is counting, and whose.
///
/// The two galleries are separate tables, so the scope is part of the identity: a
/// product with id 7 and a SKU with id 7 are different galleries and must not share
/// an entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageScope {
    Product,
    Sku,
}

impl ImageScope {
    /// The stable label a cache key and a log line use.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::Sku => "sku",
        }
    }

    /// How the scope reads in a sentence. "A SKU gallery", not "a sku gallery".
    pub const fn label(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::Sku => "SKU",
        }
    }
}

/// Caches how many pictures a gallery holds, for the upload limit.
///
/// A count is read on every upload and changes only on an upload or a delete, so a
/// cached value saves a query that is cheap but always in the way of a write. The
/// caller invalidates on both of those and nowhere else.
///
/// This is a convenience, not a guarantee: a stale entry can let the count read low
/// and an upload past the cap, or read high and refuse one. The limit is a product
/// rule checked here rather than a database constraint, which is what makes that
/// acceptable — see `MAX_PRODUCT_IMAGES`.
///
/// Failures are best-effort and never change the caller's result: a missing,
/// expired, or undecodable entry is a miss, and a failed write is ignored.
pub trait ImageCountCache: Send + Sync {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ImageScope,
        owner_id: i64,
    ) -> CacheFuture<'a, Option<u64>>;

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ImageScope,
        owner_id: i64,
        count: u64,
    ) -> CacheFuture<'a, ()>;

    /// Drop the entry after an upload or a delete, so the next read is fresh.
    fn remove<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ImageScope,
        owner_id: i64,
    ) -> CacheFuture<'a, ()>;
}
