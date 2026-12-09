use crate::domain::models::{AppContext, entity::Product};

use super::super::{Page, PageSlice, UsecaseFuture};

/// Product CRUD for the catalog.
///
/// Brand, model, and manufacturer together identify a product and may be updated.
/// Deleting a product removes its variants, SKUs, prices, and stock through
/// cascades; the implementation must guard stock and warn before deleting.
pub trait ManageProduct: Send + Sync {
    fn create_product<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateProduct,
    ) -> UsecaseFuture<'a, Product>;

    fn update_product<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateProduct,
    ) -> UsecaseFuture<'a, Product>;

    fn delete_product<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()>;

    fn list_products<'a>(
        &'a self,
        context: &'a AppContext,
        request: ListProducts,
    ) -> UsecaseFuture<'a, PageSlice<Product>>;

    fn get_product<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, Product>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateProduct {
    pub brand: String,
    pub model: String,
    pub manufacturer: String,
    pub description: String,
    /// Internal item code. An empty string is stored as absent.
    pub code: Option<String>,
    /// ISO 4217 code every price of this product will use.
    pub currency: String,
}

/// A partial edit. `Option<String>` leaves a field alone; the `set_*` flag says the
/// caller sent it, and a `None` value under a set flag clears the column.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateProduct {
    pub id: i64,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub manufacturer: Option<String>,
    pub description: Option<String>,
    pub code: Option<String>,
    pub set_code: bool,
    /// `None` leaves the currency alone. Changing it needs an unpriced product.
    pub currency: Option<String>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ListProducts {
    pub brand_contains: Option<String>,
    pub name_contains: Option<String>,
    pub page: Page,
}
