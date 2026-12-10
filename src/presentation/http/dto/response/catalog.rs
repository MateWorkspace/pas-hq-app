use serde::Serialize;

use crate::domain::{
    contracts::utility::ExchangeRate,
    models::{
        Currency,
        entity::{Price, Product, ProductSku, ProductVariant, ProductVariantSelection},
    },
    usecases::catalog::currency::{CurrencyChange, CurrencyConversion},
    usecases::catalog::sku::SkuRegenerationPlan,
};

use super::{model::AuditResponse, page::PageResponse};

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct ProductResponse {
    pub id: i64,
    pub brand: String,
    pub model: String,
    pub manufacturer: String,
    pub description: String,
    pub code: Option<String>,
    pub currency: String,
    /// Whether any price exists, so a currency change would need conversion.
    pub has_prices: bool,
    /// Whether every active SKU has a global price; site overrides are optional.
    pub prices_complete: bool,
    /// Presigned URL of the position-0 image, or `None` when there is no cover.
    /// Only the list and the detail read it; it is filled by the handler.
    pub cover_url: Option<String>,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct ProductListResponse {
    pub data: Vec<ProductResponse>,
    pub page: PageResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct VariantResponse {
    pub id: i64,
    pub product_id: i64,
    pub name: String,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct SelectionResponse {
    pub id: i64,
    pub product_variant_id: i64,
    pub name: String,
    pub description: String,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct SkuResponse {
    pub id: i64,
    pub product_id: i64,
    pub selection_key: String,
    pub code: String,
    /// Printed EAN/UPC for this combination.
    pub barcode: Option<String>,
    /// Whether this combination is currently sold.
    pub is_active: bool,
    /// Presigned URL of the position-0 image, or `None`.
    pub thumbnail_url: Option<String>,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PriceResponse {
    pub id: i64,
    pub sku_id: i64,
    pub location_id: Option<i64>,
    /// Exact decimal rendered as text.
    pub amount: String,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct RegenerationPlanResponse {
    pub created_keys: Vec<String>,
    pub removed_skus: Vec<RemovedSkuResponse>,
    pub retained_keys: Vec<String>,
    pub destroys_stock: bool,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct RemovedSkuResponse {
    pub sku_id: i64,
    pub selection_key: String,
    pub stock_on_hand: i64,
}

pub(crate) fn product(value: Product) -> ProductResponse {
    ProductResponse {
        id: value.id,
        brand: value.brand,
        model: value.model,
        manufacturer: value.manufacturer,
        description: value.description,
        code: value.code,
        currency: value.currency,
        has_prices: value.has_prices,
        prices_complete: value.prices_complete,
        cover_url: None,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

pub(crate) fn variant(value: ProductVariant) -> VariantResponse {
    VariantResponse {
        id: value.id,
        product_id: value.product_id,
        name: value.name,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

pub(crate) fn selection(value: ProductVariantSelection) -> SelectionResponse {
    SelectionResponse {
        id: value.id,
        product_variant_id: value.product_variant_id,
        name: value.name,
        description: value.description,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

pub(crate) fn sku(value: ProductSku) -> SkuResponse {
    SkuResponse {
        id: value.id,
        product_id: value.product_id,
        selection_key: value.selection_key,
        code: value.code,
        barcode: value.barcode,
        is_active: value.is_active,
        thumbnail_url: None,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

pub(crate) fn price(value: Price) -> PriceResponse {
    PriceResponse {
        id: value.id,
        sku_id: value.sku_id,
        location_id: value.location_id,
        amount: value.amount.to_string(),
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

pub(crate) fn regeneration_plan(value: SkuRegenerationPlan) -> RegenerationPlanResponse {
    RegenerationPlanResponse {
        created_keys: value.created_keys,
        removed_skus: value
            .removed_skus
            .into_iter()
            .map(|sku| RemovedSkuResponse {
                sku_id: sku.sku_id,
                selection_key: sku.selection_key,
                stock_on_hand: sku.stock_on_hand,
            })
            .collect(),
        retained_keys: value.retained_keys,
        destroys_stock: value.destroys_stock,
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct ImageResponse {
    pub id: i64,
    /// Presigned and short-lived; `None` when object storage is not configured.
    pub url: Option<String>,
    pub alt_text: String,
    pub position: i32,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct ImageListResponse {
    pub data: Vec<ImageResponse>,
}

pub(crate) fn image(value: crate::domain::usecases::catalog::image::ImageView) -> ImageResponse {
    ImageResponse {
        id: value.id,
        url: value.url,
        alt_text: value.alt_text,
        position: value.position,
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct CurrencyResponse {
    pub code: &'static str,
    pub name: &'static str,
    pub symbol: &'static str,
    pub minor_units: u32,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct ExchangeRateResponse {
    pub from: String,
    pub to: String,
    /// Exact decimal rendered as text.
    pub rate: String,
    pub date: String,
    pub source: String,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct CurrencyChangeResponse {
    pub product: ProductResponse,
    pub conversion: Option<ConversionResponse>,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct ConversionResponse {
    pub from: String,
    pub to: String,
    pub rate: String,
    pub date: String,
    pub source: String,
    pub prices: u64,
}

pub(crate) fn currency(value: Currency) -> CurrencyResponse {
    CurrencyResponse {
        code: value.code,
        name: value.name,
        symbol: value.symbol,
        minor_units: value.minor_units,
    }
}

pub(crate) fn exchange_rate(value: ExchangeRate) -> ExchangeRateResponse {
    ExchangeRateResponse {
        from: value.from,
        to: value.to,
        rate: value.rate.to_string(),
        date: value.date.to_string(),
        source: value.source,
    }
}

pub(crate) fn currency_change(value: CurrencyChange) -> CurrencyChangeResponse {
    CurrencyChangeResponse {
        product: product(value.product),
        conversion: value.conversion.map(conversion),
    }
}

fn conversion(value: CurrencyConversion) -> ConversionResponse {
    ConversionResponse {
        from: value.from,
        to: value.to,
        rate: value.rate.to_string(),
        date: value.date.to_string(),
        source: value.source,
        prices: value.prices,
    }
}
