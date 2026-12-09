use crate::domain::{
    contracts::utility::DbExecutor,
    models::{AppContext, entity::Product},
};

use super::{Pagination, RepositoryFuture};
use crate::domain::usecases::PageSlice;

/// Persistence for product models.
///
/// A duplicate brand/model/manufacturer is reported as
/// `PRODUCT_BRAND_MODEL_MANUFACTURER_CONFLICT`; a missing product as
/// `PRODUCT_NOT_FOUND`. Deleting a product cascades its variants, SKUs, prices,
/// inventories, and movement references.
pub trait ProductRepository: Send + Sync {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, Product>;

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<Product>>;

    fn list<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        filter: ListArgs,
    ) -> RepositoryFuture<'a, PageSlice<Product>>;

    fn update<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, Product>;

    fn delete<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, ()>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateArgs {
    pub brand: String,
    pub model: String,
    pub manufacturer: String,
    pub description: String,
    pub code: Option<String>,
    /// Uppercase ISO 4217 code, already validated by the application.
    pub currency: String,
    pub created_by: Option<i64>,
}

/// Fields left `None` are unchanged.
///
/// The optional columns need a second pair of flags. `None` alone cannot say whether
/// the caller wants the code left alone or set to NULL, and those are different
/// requests: one edits a description, the other removes a barcode.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateArgs {
    pub brand: Option<String>,
    pub model: Option<String>,
    pub manufacturer: Option<String>,
    pub description: Option<String>,
    pub code: Option<String>,
    pub set_code: bool,
    /// `None` leaves the currency alone; a value is uppercased and validated by the
    /// application, which also refuses a change once the product has prices.
    pub currency: Option<String>,
    pub updated_by: Option<i64>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ListArgs {
    pub brand_contains: Option<String>,
    pub name_contains: Option<String>,
    pub pagination: Pagination,
}
