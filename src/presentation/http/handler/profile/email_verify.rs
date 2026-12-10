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
        request::profile::VerifyEmailRequest,
        response::{
            error::{ApiError, ErrorResponse},
            profile::{EmailVerificationChallengeResponse, email_verification_challenge},
        },
    },
    middleware::RequestContext,
};

use super::email_verify_errmap::{send_error, verify_error};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(send_email_verification))
        .routes(routes!(verify_email))
}

#[utoipa::path(
    post,
    path = "/v1/profile/email/verification",
    tag = "Profile",
    operation_id = "sendEmailVerification",
    summary = "Send or resend an email-verification code",
    description = "Self-service. Returns the email, an opaque session id, and the \
                   server-owned expiry and resend clocks. Error codes: \
                   AUTHENTICATION_REQUIRED, CREDENTIALS_NOT_FOUND, \
                   EMAIL_VERIFICATION_FAILED, EMAIL_VERIFICATION_UNAVAILABLE, \
                   EMAIL_VERIFICATION_SEND_FAILED, EMAIL_NOT_SET, \
                   EMAIL_ALREADY_VERIFIED, EMAIL_VERIFICATION_RESEND_TOO_SOON.",
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The active challenge", body = EmailVerificationChallengeResponse),
        (status = 400, description = "No email address is set", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The credentials no longer exist", body = ErrorResponse),
        (status = 409, description = "The email is already verified", body = ErrorResponse),
        (status = 429, description = "Another code was requested too soon", body = ErrorResponse),
        (status = 503, description = "Mail is not configured or delivery failed", body = ErrorResponse),
        (status = 500, description = "The challenge could not be prepared", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    post,
    path = "/v1/profile/email/verification/verify",
    tag = "Profile",
    operation_id = "verifyEmail",
    summary = "Consume an email-verification code",
    description = "Five wrong attempts discard the challenge. Changing or clearing \
                   the email removes any active challenge. Error codes: \
                   AUTHENTICATION_REQUIRED, CREDENTIALS_NOT_FOUND, \
                   EMAIL_VERIFICATION_FAILED, EMAIL_OTP_FORMAT_INVALID, EMAIL_NOT_SET, \
                   EMAIL_ALREADY_VERIFIED, EMAIL_OTP_NOT_REQUESTED, EMAIL_OTP_EXPIRED, \
                   EMAIL_OTP_INVALID, EMAIL_OTP_ATTEMPTS_EXCEEDED, \
                   EMAIL_VERIFICATION_UNAVAILABLE.",
    request_body = VerifyEmailRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The email is verified"),
        (status = 400, description = "The code or session is invalid or expired", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The credentials no longer exist", body = ErrorResponse),
        (status = 409, description = "The email is already verified", body = ErrorResponse),
        (status = 429, description = "Too many incorrect attempts", body = ErrorResponse),
        (status = 503, description = "Email verification is unavailable", body = ErrorResponse),
        (status = 500, description = "The code could not be checked", body = ErrorResponse)
    )
)]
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
