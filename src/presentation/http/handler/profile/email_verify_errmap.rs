use crate::domain::models::{
    EmailVerificationError, RepositoryError, UsecaseError, ValidatorError,
};
use crate::presentation::http::dto::response::error::ApiError;

fn common(error: &UsecaseError) -> Option<ApiError> {
    match error {
        UsecaseError::Unauthorized => Some(ApiError::unauthorized(
            "AUTHENTICATION_REQUIRED",
            "You must be signed in to verify your email address.",
        )),
        UsecaseError::Repository(RepositoryError::BaseAuthNotFound) => Some(ApiError::not_found(
            "CREDENTIALS_NOT_FOUND",
            "Your sign-in credentials could not be found.",
        )),
        UsecaseError::Repository(_) => Some(ApiError::internal(
            "EMAIL_VERIFICATION_FAILED",
            "Email verification could not be completed right now. Please try again.",
        )),
        _ => None,
    }
}

pub(crate) fn send_error(error: UsecaseError) -> ApiError {
    if let Some(mapped) = common(&error) {
        return mapped;
    }

    match error {
        UsecaseError::EmailVerification(EmailVerificationError::NotConfigured) => {
            ApiError::service_unavailable(
                "EMAIL_VERIFICATION_UNAVAILABLE",
                "Email verification is not available on this installation.",
            )
        }
        UsecaseError::EmailVerification(EmailVerificationError::DeliveryFailed) => {
            ApiError::service_unavailable(
                "EMAIL_VERIFICATION_SEND_FAILED",
                "The verification email could not be sent. Try again later.",
            )
        }
        UsecaseError::EmailVerification(EmailVerificationError::EmailMissing) => {
            ApiError::bad_request("EMAIL_NOT_SET", "Add an email address before verifying it.")
        }
        UsecaseError::EmailVerification(EmailVerificationError::AlreadyVerified) => {
            ApiError::conflict(
                "EMAIL_ALREADY_VERIFIED",
                "This email address is already verified.",
            )
        }
        UsecaseError::EmailVerification(EmailVerificationError::ResendTooSoon {
            retry_after_seconds,
        }) => ApiError::too_many_requests(
            "EMAIL_VERIFICATION_RESEND_TOO_SOON",
            format!("Wait {retry_after_seconds} seconds before requesting another code."),
        ),
        UsecaseError::EmailVerification(EmailVerificationError::GenerationFailed)
        | UsecaseError::EmailVerification(EmailVerificationError::HashFailed) => {
            ApiError::internal(
                "EMAIL_VERIFICATION_FAILED",
                "The verification code could not be prepared. Please try again.",
            )
        }
        other => ApiError::internal(
            "EMAIL_VERIFICATION_FAILED",
            format!(
                "Email verification could not be completed. ({})",
                other.code()
            ),
        ),
    }
}

pub(crate) fn verify_error(error: UsecaseError) -> ApiError {
    if let Some(mapped) = common(&error) {
        return mapped;
    }

    match error {
        UsecaseError::Validation(ValidatorError::EmailOtpFormatInvalid) => {
            ApiError::bad_request("EMAIL_OTP_FORMAT_INVALID", "Enter the 6-digit code.")
        }
        UsecaseError::EmailVerification(EmailVerificationError::EmailMissing) => {
            ApiError::bad_request("EMAIL_NOT_SET", "Add an email address before verifying it.")
        }
        UsecaseError::EmailVerification(EmailVerificationError::AlreadyVerified) => {
            ApiError::conflict(
                "EMAIL_ALREADY_VERIFIED",
                "This email address is already verified.",
            )
        }
        UsecaseError::EmailVerification(EmailVerificationError::NotRequested) => {
            ApiError::bad_request(
                "EMAIL_OTP_NOT_REQUESTED",
                "Request a verification code first.",
            )
        }
        UsecaseError::EmailVerification(EmailVerificationError::Expired) => ApiError::bad_request(
            "EMAIL_OTP_EXPIRED",
            "That code has expired. Request a new one.",
        ),
        UsecaseError::EmailVerification(EmailVerificationError::InvalidCode) => {
            ApiError::bad_request("EMAIL_OTP_INVALID", "That verification code is incorrect.")
        }
        UsecaseError::EmailVerification(EmailVerificationError::AttemptsExceeded) => {
            ApiError::too_many_requests(
                "EMAIL_OTP_ATTEMPTS_EXCEEDED",
                "Too many incorrect attempts. Request a new code.",
            )
        }
        UsecaseError::EmailVerification(EmailVerificationError::NotConfigured) => {
            ApiError::service_unavailable(
                "EMAIL_VERIFICATION_UNAVAILABLE",
                "Email verification is not available on this installation.",
            )
        }
        other => ApiError::internal(
            "EMAIL_VERIFICATION_FAILED",
            format!(
                "Email verification could not be completed. ({})",
                other.code()
            ),
        ),
    }
}
