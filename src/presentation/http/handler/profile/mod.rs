use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::presentation::http::Dependencies;

pub(crate) mod account;
pub(crate) mod api_key;
pub(crate) mod api_key_errmap;
pub(crate) mod avatar;
pub(crate) mod email_verify;
pub(crate) mod email_verify_errmap;
pub(crate) mod profile_errmap;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .merge(account::routes())
        .merge(api_key::routes())
        .merge(avatar::routes())
        .merge(email_verify::routes())
}
