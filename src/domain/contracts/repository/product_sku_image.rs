use crate::domain::{
    contracts::utility::DbExecutor,
    models::{AppContext, entity::ProductSkuImage},
};

use super::RepositoryFuture;

/// Persistence for a SKU's pictures.
///
/// The same rules as [`super::ProductImageRepository`], scoped to one SKU. These rows
/// cascade from `sku_id`, and SKUs are regenerated when a product's variant design
/// changes, so `list_object_keys_for_product` exists: a regeneration must collect the
/// keys of the SKUs it is about to remove before the delete, or their objects are
/// orphaned in the bucket with no row naming them.
pub trait ProductSkuImageRepository: Send + Sync {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateImageArgs,
    ) -> RepositoryFuture<'a, ProductSkuImage>;

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<ProductSkuImage>>;

    fn list_by_sku<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, Vec<ProductSkuImage>>;

    /// The thumbnail row of one SKU, which is position 0.
    /// How many pictures this SKU has.
    fn count_by_sku<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, u64>;

    fn find_thumbnail<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, Option<ProductSkuImage>>;

    fn list_object_keys<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, Vec<String>>;

    /// Every SKU image key of a product, grouped by SKU id, for a purge before a
    /// product delete or a regeneration. The SKU id travels with the key so the
    /// purge can address the right scope.
    fn list_object_keys_for_product<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Vec<SkuImageKey>>;

    fn update_alt_text<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        alt_text: String,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, ProductSkuImage>;

    fn reorder<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
        ordered_ids: Vec<i64>,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, Vec<ProductSkuImage>>;

    /// Delete one row and return the object key it named.
    fn delete<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, String>;

    /// Every image key of the given SKUs, for a purge before they are removed.
    fn list_object_keys_of_skus<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_ids: Vec<i64>,
    ) -> RepositoryFuture<'a, Vec<String>>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateImageArgs {
    pub sku_id: i64,
    pub object_key: String,
    pub alt_text: String,
    pub created_by: Option<i64>,
}

/// One object key and the SKU that owns it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SkuImageKey {
    pub sku_id: i64,
    pub object_key: String,
}
