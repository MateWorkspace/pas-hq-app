use serde::Deserialize;

use crate::domain::usecases::catalog::sku::{RegenerateProductSkusInput, UpdateSku};

/// The operator-facing fields of one SKU.
///
/// The dialog sends code and barcode together; the row's toggle sends only
/// `is_active`, which is why that field is optional and the other two are written
/// as given (a missing one clears it).
#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateSkuRequest {
    /// Absent leaves the code alone; a string sets it. `null` is refused downstream.
    #[serde(default, deserialize_with = "double_option")]
    pub code: Option<Option<String>>,
    /// Absent leaves the barcode alone; `null` clears it; a string sets it.
    #[serde(default, deserialize_with = "double_option")]
    pub barcode: Option<Option<String>>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

/// Tell "key absent" from "key present and null".
fn double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl UpdateSkuRequest {
    pub(crate) fn into_set(self, sku_id: i64) -> UpdateSku {
        UpdateSku {
            sku_id,
            code: self.code,
            barcode: self.barcode,
            is_active: self.is_active,
        }
    }
}

#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct RegenerateQuery {
    #[serde(default)]
    #[param(required = false, default = false)]
    pub dry_run: bool,
}

impl RegenerateQuery {
    pub(crate) fn into_input(self, product_id: i64) -> RegenerateProductSkusInput {
        RegenerateProductSkusInput {
            product_id,
            dry_run: self.dry_run,
        }
    }
}
