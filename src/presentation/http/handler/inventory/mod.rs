use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::presentation::http::Dependencies;

mod stock;
mod stock_errmap;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    stock::routes()
}
