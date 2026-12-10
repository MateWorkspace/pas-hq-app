use std::sync::Arc;

use axum::{Json, extract::State};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{Dependencies, dto::response::version::VersionResponse};

/// Public build metadata. This route has no request body and cannot fail, so it
/// needs no `*_errmap.rs` companion.
#[utoipa::path(
    get,
    path = "/v1/version",
    tag = "Version",
    operation_id = "getVersion",
    summary = "Read the running build's name and version",
    responses((status = 200, description = "Build metadata", body = VersionResponse))
)]
async fn version(State(dependencies): State<Arc<Dependencies>>) -> Json<VersionResponse> {
    Json(VersionResponse::from(dependencies.app_info))
}

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new().routes(routes!(version))
}
