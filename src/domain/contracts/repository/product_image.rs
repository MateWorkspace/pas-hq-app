use crate::domain::{
    contracts::utility::DbExecutor,
    models::{AppContext, entity::ProductImage},
};

use super::RepositoryFuture;

/// Persistence for a product's global pictures.
///
/// `position` is contiguous from 0 and unique per product; position 0 is the cover.
/// A duplicate position is `PRODUCT_IMAGE_POSITION_CONFLICT`, a missing row
/// `PRODUCT_IMAGE_NOT_FOUND`. Deleting a product cascades these rows, and the
/// application must read `object_key` first so the objects can be removed after the
/// commit.
pub trait ProductImageRepository: Send + Sync {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateImageArgs,
    ) -> RepositoryFuture<'a, ProductImage>;

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<ProductImage>>;

    fn list_by_product<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Vec<ProductImage>>;

    /// How many pictures this product has.
    ///
    /// A separate query rather than `list_by_product().len()`, because the upload
    /// guard only needs the number and should not transfer every row to get it.
    fn count_by_product<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, u64>;

    /// The cover row, which is position 0.
    fn find_cover<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Option<ProductImage>>;

    /// Every object key of a product's gallery, for a purge before a delete.
    fn list_object_keys<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Vec<String>>;

    fn update_alt_text<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        alt_text: String,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, ProductImage>;

    /// Rewrite every position for a product from a complete ordering.
    ///
    /// Takes the whole permutation rather than one position at a time: a reorder is
    /// one intent, and N single-position writes would pass through transient
    /// duplicate positions for no benefit.
    fn reorder<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
        ordered_ids: Vec<i64>,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, Vec<ProductImage>>;

    /// Delete one row and return the object key it named.
    fn delete<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, String>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateImageArgs {
    pub product_id: i64,
    pub object_key: String,
    pub alt_text: String,
    pub created_by: Option<i64>,
}
