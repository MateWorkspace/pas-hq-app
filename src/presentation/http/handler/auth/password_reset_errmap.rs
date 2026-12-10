use crate::domain::models::{
    PasswordError, PasswordResetError, RepositoryError, UsecaseError, ValidatorError,
};
use crate::presentation::http::dto::response::error::ApiError;

fn common(error: &UsecaseError) -> Option<ApiError> {
    match error {
        UsecaseError::PasswordReset(PasswordResetError::Unavailable) => {
            Some(ApiError::bad_request(
                "PASSWORD_RESET_UNAVAILABLE",
                "This account has no verified email address. Contact the administrator.",
            ))
        }
        UsecaseError::PasswordReset(PasswordResetError::NotConfigured) => {
            Some(ApiError::service_unavailable(
                "PASSWORD_RESET_UNAVAILABLE",
                "Password recovery is not available on this installation.",
            ))
        }
        UsecaseError::PasswordReset(PasswordResetError::DeliveryFailed) => {
            Some(ApiError::service_unavailable(
                "PASSWORD_RESET_SEND_FAILED",
                "The reset email could not be sent. Try again later.",
            ))
        }
        UsecaseError::PasswordReset(PasswordResetError::ResendTooSoon {
            retry_after_seconds,
        }) => Some(ApiError::too_many_requests(
            "PASSWORD_RESET_RESEND_TOO_SOON",
            format!("Wait {retry_after_seconds} seconds before requesting another code."),
        )),
        UsecaseError::PasswordReset(PasswordResetError::NotRequested) => {
            Some(ApiError::bad_request(
                "PASSWORD_RESET_NOT_REQUESTED",
                "Start the password reset again.",
            ))
        }
        UsecaseError::PasswordReset(PasswordResetError::Expired) => Some(ApiError::bad_request(
            "PASSWORD_RESET_EXPIRED",
            "This password reset has expired. Start again.",
        )),
        UsecaseError::PasswordReset(PasswordResetError::InvalidCode) => {
            Some(ApiError::bad_request(
                "PASSWORD_RESET_CODE_INVALID",
                "That reset code is incorrect.",
            ))
        }
        UsecaseError::PasswordReset(PasswordResetError::AttemptsExceeded) => {
            Some(ApiError::too_many_requests(
                "PASSWORD_RESET_ATTEMPTS_EXCEEDED",
                "Too many incorrect attempts. Request a new code.",
            ))
        }
        UsecaseError::PasswordReset(PasswordResetError::NotVerified) => {
            Some(ApiError::bad_request(
                "PASSWORD_RESET_NOT_VERIFIED",
                "Verify the reset code before choosing a new password.",
            ))
        }
        UsecaseError::PasswordReset(PasswordResetError::GenerationFailed)
        | UsecaseError::PasswordReset(PasswordResetError::HashFailed) => Some(ApiError::internal(
            "PASSWORD_RESET_FAILED",
            "We could not prepare the reset code. Please try again.",
        )),
        UsecaseError::Repository(RepositoryError::BaseAuthNotFound)
        | UsecaseError::Repository(RepositoryError::PasswordResetNotFound) => {
            Some(ApiError::bad_request(
                "PASSWORD_RESET_NOT_REQUESTED",
                "Start the password reset again.",
            ))
        }
        UsecaseError::Repository(_) => Some(ApiError::internal(
            "PASSWORD_RESET_FAILED",
            "The password reset could not be completed. Please try again.",
        )),
        UsecaseError::Unauthorized => Some(ApiError::unauthorized(
            "AUTHENTICATION_REQUIRED",
            "You must be signed in to do that.",
        )),
        _ => None,
    }
}

fn password_validation(error: &ValidatorError) -> Option<ApiError> {
    let mapped = match error {
        ValidatorError::PasswordTooShort => {
            ApiError::bad_request("PASSWORD_TOO_SHORT", "at least 8 characters")
        }
        ValidatorError::PasswordTooLong => {
            ApiError::bad_request("PASSWORD_TOO_LONG", "at most 72 characters")
        }
        ValidatorError::PasswordMissingUppercase => {
            ApiError::bad_request("PASSWORD_MISSING_UPPERCASE", "needs an uppercase letter")
        }
        ValidatorError::PasswordMissingLowercase => {
            ApiError::bad_request("PASSWORD_MISSING_LOWERCASE", "needs a lowercase letter")
        }
        ValidatorError::PasswordMissingDigit => {
            ApiError::bad_request("PASSWORD_MISSING_DIGIT", "needs a number")
        }
        ValidatorError::PasswordMissingSymbol => {
            ApiError::bad_request("PASSWORD_MISSING_SYMBOL", "needs a symbol")
        }
        ValidatorError::EmailOtpFormatInvalid => {
            ApiError::bad_request("EMAIL_OTP_FORMAT_INVALID", "Enter the 6-digit code.")
        }
        _ => return None,
    };
    Some(mapped)
}

fn map(error: UsecaseError) -> ApiError {
    if let Some(mapped) = common(&error) {
        return mapped;
    }
    match &error {
        UsecaseError::Validation(validation) => {
            password_validation(validation).unwrap_or_else(|| {
                ApiError::internal(
                    "PASSWORD_RESET_FAILED",
                    format!(
                        "The password reset could not be completed. ({})",
                        error.code()
                    ),
                )
            })
        }
        UsecaseError::Password(PasswordError::HashFailed) => ApiError::internal(
            "PASSWORD_RESET_FAILED",
            "We could not secure the new password. Please try again.",
        ),
        _ => ApiError::internal(
            "PASSWORD_RESET_FAILED",
            format!(
                "The password reset could not be completed. ({})",
                error.code()
            ),
        ),
    }
}

pub(crate) fn request_error(error: UsecaseError) -> ApiError {
    map(error)
}

pub(crate) fn resend_error(error: UsecaseError) -> ApiError {
    map(error)
}

pub(crate) fn verify_error(error: UsecaseError) -> ApiError {
    map(error)
}

pub(crate) fn complete_error(error: UsecaseError) -> ApiError {
    map(error)
}
