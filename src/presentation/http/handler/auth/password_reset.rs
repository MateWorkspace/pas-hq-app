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
        request::auth::password_reset::{
            CompletePasswordResetRequest, RequestPasswordResetRequest, ResendPasswordResetRequest,
            VerifyPasswordResetRequest,
        },
        response::{
            auth::password_reset::PasswordResetChallengeResponse,
            error::{ApiError, ErrorResponse},
        },
    },
    middleware::RequestContext,
};

use super::password_reset_errmap::{complete_error, request_error, resend_error, verify_error};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(request_reset))
        .routes(routes!(resend_reset))
        .routes(routes!(verify_reset))
        .routes(routes!(complete_reset))
}

#[utoipa::path(
    post,
    path = "/v1/auth/password-reset",
    tag = "Auth",
    operation_id = "requestPasswordReset",
    summary = "Send a password-reset code to a verified email",
    description = "Accepts a username or a verified email. An unknown account and an \
                   account without a verified email answer identically with the \
                   contact-the-administrator message. Sends at most one active \
                   challenge per user. Error codes: PASSWORD_RESET_UNAVAILABLE, \
                   PASSWORD_RESET_SEND_FAILED, PASSWORD_RESET_RESEND_TOO_SOON, \
                   PASSWORD_RESET_NOT_REQUESTED, PASSWORD_RESET_EXPIRED, \
                   PASSWORD_RESET_CODE_INVALID, PASSWORD_RESET_ATTEMPTS_EXCEEDED, \
                   PASSWORD_RESET_NOT_VERIFIED, PASSWORD_RESET_FAILED, \
                   AUTHENTICATION_REQUIRED.",
    request_body = RequestPasswordResetRequest,
    responses(
        (status = 200, description = "A challenge was sent; the full address is masked", body = PasswordResetChallengeResponse),
        (status = 400, description = "The identifier is unusable or the account has no verified email", body = ErrorResponse),
        (status = 429, description = "Another code was requested too soon", body = ErrorResponse),
        (status = 503, description = "Mail is not configured or delivery failed", body = ErrorResponse),
        (status = 500, description = "The challenge could not be prepared", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    post,
    path = "/v1/auth/password-reset/resend",
    tag = "Auth",
    operation_id = "resendPasswordReset",
    summary = "Replace an active password-reset challenge with a new code",
    description = "Same error surface as the first request. A resend replaces the \
                   previous code and restarts its expiry.",
    request_body = ResendPasswordResetRequest,
    responses(
        (status = 200, description = "A replacement challenge", body = PasswordResetChallengeResponse),
        (status = 400, description = "The reset session is unknown, expired, or unusable", body = ErrorResponse),
        (status = 429, description = "Another code was requested too soon", body = ErrorResponse),
        (status = 503, description = "Mail is not configured or delivery failed", body = ErrorResponse),
        (status = 500, description = "The challenge could not be prepared", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    post,
    path = "/v1/auth/password-reset/verify",
    tag = "Auth",
    operation_id = "verifyPasswordReset",
    summary = "Consume a password-reset code and authorise the reset session",
    description = "Five wrong codes discard the challenge. After verification the \
                   session may complete the reset. Error codes include the shared \
                   reset surface: PASSWORD_RESET_CODE_INVALID, \
                   PASSWORD_RESET_ATTEMPTS_EXCEEDED, PASSWORD_RESET_EXPIRED, \
                   PASSWORD_RESET_NOT_REQUESTED, PASSWORD_RESET_FAILED.",
    request_body = VerifyPasswordResetRequest,
    responses(
        (status = 204, description = "The code was accepted"),
        (status = 400, description = "The code or session is invalid or expired", body = ErrorResponse),
        (status = 429, description = "Too many incorrect attempts", body = ErrorResponse),
        (status = 500, description = "The code could not be checked", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    post,
    path = "/v1/auth/password-reset/complete",
    tag = "Auth",
    operation_id = "completePasswordReset",
    summary = "Set a new password and consume the verified reset session",
    description = "Requires a verified reset session. Applies the password policy and \
                   changes the password in one transaction. Error codes include \
                   PASSWORD_TOO_SHORT, PASSWORD_TOO_LONG, PASSWORD_MISSING_UPPERCASE, \
                   PASSWORD_MISSING_LOWERCASE, PASSWORD_MISSING_DIGIT, \
                   PASSWORD_MISSING_SYMBOL, PASSWORD_RESET_NOT_VERIFIED, \
                   PASSWORD_RESET_EXPIRED, PASSWORD_RESET_FAILED.",
    request_body = CompletePasswordResetRequest,
    responses(
        (status = 204, description = "The password was changed"),
        (status = 400, description = "The password is invalid or the session is not verified", body = ErrorResponse),
        (status = 500, description = "The password could not be changed", body = ErrorResponse)
    )
)]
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
