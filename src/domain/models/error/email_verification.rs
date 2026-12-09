use std::{error::Error as StdError, fmt};

/// Email-verification failures with stable diagnostic codes.
///
/// No variant carries a code, hash, session, or recipient. The two delivery
/// failures are separated so presentation can tell "this installation has no
/// mailer" from "both relays refused the message".
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EmailVerificationError {
    NotConfigured,
    DeliveryFailed,
    EmailMissing,
    AlreadyVerified,
    ResendTooSoon { retry_after_seconds: u64 },
    NotRequested,
    Expired,
    InvalidCode,
    AttemptsExceeded,
    GenerationFailed,
    HashFailed,
}

impl EmailVerificationError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotConfigured => "EMAIL_VERIFICATION_UNAVAILABLE",
            Self::DeliveryFailed => "EMAIL_VERIFICATION_SEND_FAILED",
            Self::EmailMissing => "EMAIL_NOT_SET",
            Self::AlreadyVerified => "EMAIL_ALREADY_VERIFIED",
            Self::ResendTooSoon { .. } => "EMAIL_VERIFICATION_RESEND_TOO_SOON",
            Self::NotRequested => "EMAIL_OTP_NOT_REQUESTED",
            Self::Expired => "EMAIL_OTP_EXPIRED",
            Self::InvalidCode => "EMAIL_OTP_INVALID",
            Self::AttemptsExceeded => "EMAIL_OTP_ATTEMPTS_EXCEEDED",
            Self::GenerationFailed => "EMAIL_OTP_GENERATION_FAILED",
            Self::HashFailed => "EMAIL_OTP_HASH_FAILED",
        }
    }
}

impl fmt::Display for EmailVerificationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => {
                formatter.write_str("email verification is not configured on this installation")
            }
            Self::DeliveryFailed => {
                formatter.write_str("the verification email could not be delivered")
            }
            Self::EmailMissing => formatter.write_str("the account has no email address"),
            Self::AlreadyVerified => formatter.write_str("the email address is already verified"),
            Self::ResendTooSoon {
                retry_after_seconds,
            } => write!(
                formatter,
                "another code can be requested in {retry_after_seconds} seconds"
            ),
            Self::NotRequested => {
                formatter.write_str("no email verification code has been requested")
            }
            Self::Expired => formatter.write_str("the email verification code has expired"),
            Self::InvalidCode => formatter.write_str("the email verification code is incorrect"),
            Self::AttemptsExceeded => {
                formatter.write_str("too many incorrect email verification attempts")
            }
            Self::GenerationFailed => {
                formatter.write_str("failed to generate an email verification code")
            }
            Self::HashFailed => formatter.write_str("failed to hash the email verification code"),
        }
    }
}

impl StdError for EmailVerificationError {}
