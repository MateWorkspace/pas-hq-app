use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::presentation::http::Dependencies;

pub(crate) mod currency;
pub(crate) mod currency_errmap;
pub(crate) mod image;
pub(crate) mod image_errmap;
pub(crate) mod price;
pub(crate) mod price_errmap;
pub(crate) mod product;
pub(crate) mod product_errmap;
pub(crate) mod sku;
pub(crate) mod sku_errmap;
pub(crate) mod variant;
pub(crate) mod variant_errmap;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .merge(currency::routes())
        .merge(product::routes())
        .merge(variant::routes())
        .merge(sku::routes())
        .merge(price::routes())
        .merge(image::routes())
}
