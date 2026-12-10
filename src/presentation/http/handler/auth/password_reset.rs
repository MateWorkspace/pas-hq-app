use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::IntoResponse,
    routing::post,
};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::auth::password_reset::{
            CompletePasswordResetRequest, RequestPasswordResetRequest, ResendPasswordResetRequest,
            VerifyPasswordResetRequest,
        },
        response::{auth::password_reset::PasswordResetChallengeResponse, error::ApiError},
    },
    middleware::RequestContext,
};

use super::password_reset_errmap::{complete_error, request_error, resend_error, verify_error};

pub(crate) fn routes() -> Router<Arc<Dependencies>> {
    Router::new()
        .route("/v1/auth/password-reset", post(request_reset))
        .route("/v1/auth/password-reset/resend", post(resend_reset))
        .route("/v1/auth/password-reset/verify", post(verify_reset))
        .route("/v1/auth/password-reset/complete", post(complete_reset))
}

async fn request_reset(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<RequestPasswordResetRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;
    let challenge = dependencies
        .password_reset
        .request_reset(&context, request.into())
        .await
        .map_err(request_error)?;

    Ok(Json::<PasswordResetChallengeResponse>(challenge.into()))
}

async fn resend_reset(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<ResendPasswordResetRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;
    let challenge = dependencies
        .password_reset
        .resend_reset(&context, request.into())
        .await
        .map_err(resend_error)?;

    Ok(Json::<PasswordResetChallengeResponse>(challenge.into()))
}

async fn verify_reset(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<VerifyPasswordResetRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;
    dependencies
        .password_reset
        .verify_reset(&context, request.into())
        .await
        .map_err(verify_error)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn complete_reset(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CompletePasswordResetRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;
    dependencies
        .password_reset
        .complete_reset(&context, request.into())
        .await
        .map_err(complete_error)?;

    Ok(StatusCode::NO_CONTENT)
}
