use std::sync::Arc;

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::auth::session::{RefreshRequest, SignInRequest},
        response::{
            auth::{SessionResponse, WhoamiResponse},
            error::{ApiError, ErrorResponse},
        },
    },
    middleware::RequestContext,
};

use super::session_errmap::{refresh_error, sign_in_error, whoami_error};

/// Credential exchange. Runs under an open context because no identity exists yet.
pub(crate) fn public_routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(sign_in))
        .routes(routes!(refresh))
        .merge(super::password_reset::routes())
}

/// Session reads. Runs under the authenticated context so the caller's own
/// identity and permissions can be resolved.
pub(crate) fn protected_routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new().routes(routes!(whoami))
}

#[utoipa::path(
    post,
    path = "/v1/auth/sign-in",
    tag = "Auth",
    operation_id = "signIn",
    summary = "Sign in with a username, verified email, or verified phone",
    description = "Exchanges credentials for an access/refresh pair and the live \
                   user with its permissions. Unverified email and phone values are \
                   never login identifiers. A bad identifier and a wrong password \
                   answer identically. Error codes: INVALID_CREDENTIALS, \
                   ACCOUNT_UNAVAILABLE, SIGN_IN_FAILED.",
    request_body = SignInRequest,
    responses(
        (status = 200, description = "The issued session", body = SessionResponse),
        (status = 400, description = "Malformed request body", body = ErrorResponse),
        (status = 401, description = "Wrong credentials or an unusable account", body = ErrorResponse),
        (status = 500, description = "The session could not be created", body = ErrorResponse)
    )
)]
async fn sign_in(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<SignInRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;
    let tokens = dependencies
        .session
        .sign_in(&context, request.into())
        .await
        .map_err(sign_in_error)?;

    Ok((StatusCode::OK, Json(SessionResponse::from(tokens))))
}

#[utoipa::path(
    post,
    path = "/v1/auth/refresh",
    tag = "Auth",
    operation_id = "refreshSession",
    summary = "Exchange a refresh token for a new session",
    description = "Refresh tokens rotate. A rejected token ends the session. Error \
                   codes: REFRESH_TOKEN_EXPIRED, REFRESH_TOKEN_INVALID, \
                   ACCOUNT_UNAVAILABLE, REFRESH_FAILED.",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "The renewed session", body = SessionResponse),
        (status = 400, description = "Malformed request body", body = ErrorResponse),
        (status = 401, description = "The refresh token is expired, invalid, or the account is unusable", body = ErrorResponse),
        (status = 500, description = "The session could not be refreshed", body = ErrorResponse)
    )
)]
async fn refresh(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<RefreshRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;
    let tokens = dependencies
        .session
        .refresh(&context, request.into())
        .await
        .map_err(refresh_error)?;

    Ok(Json(SessionResponse::from(tokens)))
}

#[utoipa::path(
    get,
    path = "/v1/auth/me",
    tag = "Auth",
    operation_id = "whoami",
    summary = "Read the caller's live user and permissions",
    description = "Re-reads the user and role from storage, so deactivation, \
                   suspension, and role changes take effect on the next request rather \
                   than at access-token expiry. Error codes: ACCOUNT_UNAVAILABLE, \
                   WHOAMI_FAILED.",
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The caller's current identity", body = WhoamiResponse),
        (status = 401, description = "The account is inactive or suspended", body = ErrorResponse),
        (status = 500, description = "The session could not be read", body = ErrorResponse)
    )
)]
async fn whoami(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<impl IntoResponse, ApiError> {
    let snapshot = dependencies
        .session
        .whoami(&context)
        .await
        .map_err(whoami_error)?;

    Ok(Json(WhoamiResponse::from(snapshot)))
}
