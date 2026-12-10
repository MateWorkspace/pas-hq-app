use serde::Deserialize;

use crate::domain::usecases::catalog::variant::{
    CreateSelection, CreateVariant, UpdateSelection, UpdateVariant,
};

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateVariantRequest {
    pub product_id: i64,
    pub name: String,
    /// Set once the operator has agreed to the SKUs this change will delete.
    #[serde(default)]
    pub delete_skus: bool,
}

impl From<CreateVariantRequest> for CreateVariant {
    fn from(value: CreateVariantRequest) -> Self {
        Self {
            product_id: value.product_id,
            name: value.name,
            delete_skus: value.delete_skus,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateVariantRequest {
    pub name: Option<String>,
}

impl UpdateVariantRequest {
    pub(crate) fn into_update(self, id: i64) -> UpdateVariant {
        UpdateVariant {
            id,
            name: self.name,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateSelectionRequest {
    pub product_variant_id: i64,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Set once the operator has agreed to the SKUs this change will delete.
    #[serde(default)]
    pub delete_skus: bool,
}

impl From<CreateSelectionRequest> for CreateSelection {
    fn from(value: CreateSelectionRequest) -> Self {
        Self {
            product_variant_id: value.product_variant_id,
            name: value.name,
            description: value.description,
            delete_skus: value.delete_skus,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateSelectionRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

impl UpdateSelectionRequest {
    pub(crate) fn into_update(self, id: i64) -> UpdateSelection {
        UpdateSelection {
            id,
            name: self.name,
            description: self.description,
        }
    }
}
