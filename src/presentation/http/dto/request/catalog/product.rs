use serde::Deserialize;

use crate::domain::usecases::catalog::product::{CreateProduct, ListProducts, UpdateProduct};

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateProductRequest {
    pub brand: String,
    pub model: String,
    pub manufacturer: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub code: Option<String>,
    /// An older client that does not send one gets IDR, the only currency in use.
    #[serde(default = "default_currency")]
    pub currency: String,
}

fn default_currency() -> String {
    "IDR".to_owned()
}

impl From<CreateProductRequest> for CreateProduct {
    fn from(value: CreateProductRequest) -> Self {
        Self {
            brand: value.brand,
            model: value.model,
            manufacturer: value.manufacturer,
            description: value.description,
            code: value.code,
            currency: value.currency,
        }
    }
}

/// A partial edit.
///
/// `code` is `Option<Option<String>>` and defaults to a missing outer layer, which
/// lets JSON express all three states a PATCH needs: the key absent leaves the
/// column alone, `null` clears it, and a string sets it. `Option<String>` alone
/// could not tell "cleared" from "not mentioned". The barcode lives on the SKU and
/// is edited there.
#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateProductRequest {
    pub brand: Option<String>,
    pub model: Option<String>,
    pub manufacturer: Option<String>,
    pub description: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub code: Option<Option<String>>,
}

impl UpdateProductRequest {
    pub(crate) fn into_update(self, id: i64) -> UpdateProduct {
        UpdateProduct {
            id,
            brand: self.brand,
            model: self.model,
            manufacturer: self.manufacturer,
            description: self.description,
            code: self.code.clone().flatten(),
            set_code: self.code.is_some(),
        }
    }
}

/// Read a field that is `null`, a value, or absent into three distinct states.
///
/// `#[serde(default)]` covers the absent case; this covers `null`, which would
/// otherwise deserialize as `None` inside the outer `Option` and be indistinguishable
/// from "not sent".
fn double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// List filter with paging.
///
/// Paging is declared here instead of flattened from `PageQuery`: the query
/// extractor uses `serde_urlencoded`, which cannot deserialize `flatten`.
#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Debug, Deserialize)]
#[into_params(parameter_in = Query)]
pub struct ListProductsQuery {
    pub brand_contains: Option<String>,
    /// One term matched against the model, the brand, the manufacturer, the code,
    /// and the barcode, so a scanned barcode and a typed brand both find their
    /// product from the same box that takes a name.
    pub name_contains: Option<String>,
    #[serde(default = "crate::presentation::http::dto::request::page::default_limit")]
    #[param(required = false, default = 10)]
    pub limit: u32,
    #[serde(default)]
    #[param(required = false, default = 0)]
    pub offset: u32,
}

impl ListProductsQuery {
    pub(crate) fn into_list(self) -> ListProducts {
        ListProducts {
            brand_contains: self.brand_contains,
            name_contains: self.name_contains,
            page: crate::presentation::http::dto::request::page::page_from(self.limit, self.offset),
        }
    }
}
