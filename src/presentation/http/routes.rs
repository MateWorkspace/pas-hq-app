use std::sync::Arc;

use axum::{Router, extract::DefaultBodyLimit, middleware};

use super::{Dependencies, dto::response::error::ApiError, handler, middleware::context};
use crate::domain::models::AppInfo;

/// Assembles the HTTP surface.
///
/// Sign-in, refresh, and the version endpoint run under an open context; every
/// other route requires a bearer token and runs under the authenticated user's
/// context.
pub fn router(dependencies: Dependencies, app_info: AppInfo) -> Router {
    let state = Arc::new(dependencies);

    let open_context = Arc::clone(&state.create_app_context);
    let auth_context = Arc::clone(&state.create_app_context);
    let auth_session = Arc::clone(&state.session);
    let auth_api_key = Arc::clone(&state.validate_api_key);

    let public = Router::new()
        .merge(handler::auth::public_routes())
        .merge(handler::version::routes(app_info))
        .layer(middleware::from_fn(move |request, next| {
            let create_app_context = Arc::clone(&open_context);
            async move { context::open(create_app_context, request, next).await }
        }));

    let protected = Router::new()
        .merge(handler::auth::protected_routes())
        .merge(handler::access::routes())
        .merge(handler::catalog::routes())
        .merge(handler::inventory::routes())
        .merge(handler::location::routes())
        .merge(handler::profile::routes())
        .layer(middleware::from_fn(move |request, next| {
            let create_app_context = Arc::clone(&auth_context);
            let session = Arc::clone(&auth_session);
            let api_keys = Arc::clone(&auth_api_key);
            async move {
                context::authenticated(create_app_context, session, api_keys, request, next).await
            }
        }));

    super::middleware::recovery(
        Router::new()
            .merge(public)
            .merge(protected)
            // Multipart is not covered by axum's 2 MB extractor limit: it reads the
            // body as a stream, so without this layer an upload of any size is
            // buffered before the handler ever sees it. 6 MB leaves room for the
            // boundary and part headers around a 5 MB image.
            .layer(DefaultBodyLimit::max(6 * 1024 * 1024))
            .fallback(not_found)
            .method_not_allowed_fallback(method_not_allowed)
            .with_state(state),
    )
}

async fn not_found() -> ApiError {
    ApiError::not_found("ROUTE_NOT_FOUND", "The requested route does not exist.")
}

async fn method_not_allowed() -> ApiError {
    ApiError::method_not_allowed("The HTTP method is not supported for this route.")
}
