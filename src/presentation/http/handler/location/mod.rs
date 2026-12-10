use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::presentation::http::Dependencies;

mod location_errmap;
mod manage;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    manage::routes()
}
