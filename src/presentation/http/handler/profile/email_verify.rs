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
        request::profile::VerifyEmailRequest,
        response::{
            error::ApiError,
            profile::{EmailVerificationChallengeResponse, email_verification_challenge},
        },
    },
    middleware::RequestContext,
};

use super::email_verify_errmap::{send_error, verify_error};

pub(crate) fn routes() -> Router<Arc<Dependencies>> {
    Router::new()
        .route(
            "/v1/profile/email/verification",
            post(send_email_verification),
        )
        .route("/v1/profile/email/verification/verify", post(verify_email))
}

async fn send_email_verification(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<impl IntoResponse, ApiError> {
    let challenge = dependencies
        .manage_email_verification
        .send_email_verification(&context)
        .await
        .map_err(send_error)?;

    Ok(Json::<EmailVerificationChallengeResponse>(
        email_verification_challenge(challenge),
    ))
}

async fn verify_email(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<VerifyEmailRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    dependencies
        .manage_email_verification
        .verify_email(&context, request.into())
        .await
        .map_err(verify_error)?;

    Ok(StatusCode::NO_CONTENT)
}
