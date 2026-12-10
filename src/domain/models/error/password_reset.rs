use std::{error::Error as StdError, fmt};

/// Password-reset failures with stable diagnostic codes.
///
/// No variant carries a code, hash, session, or address.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PasswordResetError {
    Unavailable,
    NotConfigured,
    DeliveryFailed,
    ResendTooSoon { retry_after_seconds: u64 },
    NotRequested,
    Expired,
    InvalidCode,
    AttemptsExceeded,
    NotVerified,
    GenerationFailed,
    HashFailed,
}

impl PasswordResetError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Unavailable => "PASSWORD_RESET_UNAVAILABLE",
            Self::NotConfigured => "PASSWORD_RESET_UNAVAILABLE",
            Self::DeliveryFailed => "PASSWORD_RESET_SEND_FAILED",
            Self::ResendTooSoon { .. } => "PASSWORD_RESET_RESEND_TOO_SOON",
            Self::NotRequested => "PASSWORD_RESET_NOT_REQUESTED",
            Self::Expired => "PASSWORD_RESET_EXPIRED",
            Self::InvalidCode => "PASSWORD_RESET_CODE_INVALID",
            Self::AttemptsExceeded => "PASSWORD_RESET_ATTEMPTS_EXCEEDED",
            Self::NotVerified => "PASSWORD_RESET_NOT_VERIFIED",
            Self::GenerationFailed => "PASSWORD_RESET_GENERATION_FAILED",
            Self::HashFailed => "PASSWORD_RESET_HASH_FAILED",
        }
    }
}

impl fmt::Display for PasswordResetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => formatter
                .write_str("the account has no verified email address for password recovery"),
            Self::NotConfigured => {
                formatter.write_str("password reset is not configured on this installation")
            }
            Self::DeliveryFailed => {
                formatter.write_str("the password-reset email could not be delivered")
            }
            Self::ResendTooSoon {
                retry_after_seconds,
            } => write!(
                formatter,
                "another reset code can be requested in {retry_after_seconds} seconds"
            ),
            Self::NotRequested => {
                formatter.write_str("no password reset has been requested for this session")
            }
            Self::Expired => formatter.write_str("the password reset has expired"),
            Self::InvalidCode => formatter.write_str("the password-reset code is incorrect"),
            Self::AttemptsExceeded => {
                formatter.write_str("too many incorrect password-reset attempts")
            }
            Self::NotVerified => {
                formatter.write_str("the password-reset code has not been verified")
            }
            Self::GenerationFailed => {
                formatter.write_str("failed to generate a password-reset code")
            }
            Self::HashFailed => formatter.write_str("failed to hash the password-reset code"),
        }
    }
}

impl StdError for PasswordResetError {}
