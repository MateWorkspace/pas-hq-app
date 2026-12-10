use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{
        HeaderName, HeaderValue, Method,
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    },
    middleware,
};
use tower_http::cors::{AllowOrigin, CorsLayer};
use utoipa_axum::router::OpenApiRouter;

use super::{
    Dependencies, HttpConfig, dto::response::error::ApiError, handler, middleware::context, openapi,
};
use crate::domain::models::AppInfo;

/// Assembles the HTTP surface.
///
/// Sign-in, refresh, version, password-reset, and the OpenAPI document run under an
/// open context; every other route requires a bearer token or API key and runs under
/// the authenticated user's context. The OpenAPI document is assembled from the same
/// handler registrations that serve the routes.
pub fn router(dependencies: Dependencies, config: HttpConfig) -> Router {
    let app_info: AppInfo = dependencies.app_info;
    let state = Arc::new(dependencies);

    let open_context = Arc::clone(&state.create_app_context);
    let auth_context = Arc::clone(&state.create_app_context);
    let auth_session = Arc::clone(&state.session);
    let auth_api_key = Arc::clone(&state.validate_api_key);

    let public =
        OpenApiRouter::with_openapi(openapi::document(&app_info, &config.public_api_base_url))
            .merge(handler::auth::public_routes())
            .merge(handler::version::routes())
            .layer(middleware::from_fn(move |request, next| {
                let create_app_context = Arc::clone(&open_context);
                async move { context::open(create_app_context, request, next).await }
            }));

    let protected = OpenApiRouter::new()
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

    let (public_router, public_document) = public.split_for_parts();
    let (protected_router, protected_document) = protected.split_for_parts();

    let mut document = public_document;
    document.merge(protected_document);

    // Serialized once: every request returns the same bytes, and the document never
    // has to be cloned as a tree.
    let openapi_json = Arc::new(serde_json::to_string(&document).unwrap_or_else(|_| "{}".into()));
    let spec_route = Router::new().route(
        "/v1/openapi.json",
        axum::routing::get(move || {
            let body = Arc::clone(&openapi_json);
            async move { ([(CONTENT_TYPE, "application/json")], (*body).clone()) }
        }),
    );

    super::middleware::recovery(
        Router::new()
            .merge(public_router)
            .merge(protected_router)
            .merge(spec_route)
            // Multipart is not covered by axum's 2 MB extractor limit: it reads the
            // body as a stream, so without this layer an upload of any size is
            // buffered before a handler ever sees it. 6 MB leaves room for the
            // boundary and part headers around a 5 MB image.
            .layer(DefaultBodyLimit::max(6 * 1024 * 1024))
            .fallback(not_found)
            .method_not_allowed_fallback(method_not_allowed)
            .with_state(state),
    )
    .layer(cors(&config.cors_origins))
}

fn cors(origins: &[String]) -> CorsLayer {
    let mut layer = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            AUTHORIZATION,
            CONTENT_TYPE,
            ACCEPT,
            HeaderName::from_static("x-api-key"),
            HeaderName::from_static("x-trace-id"),
        ])
        .max_age(Duration::from_secs(3600));

    if !origins.is_empty() {
        let allowed = origins
            .iter()
            .filter_map(|origin| HeaderValue::from_str(origin).ok())
            .collect::<Vec<_>>();
        layer = layer.allow_origin(AllowOrigin::list(allowed));
    }

    layer
}

async fn not_found() -> ApiError {
    ApiError::not_found("ROUTE_NOT_FOUND", "The requested route does not exist.")
}

async fn method_not_allowed() -> ApiError {
    ApiError::method_not_allowed("The HTTP method is not supported for this route.")
}
