use crate::domain::models::{AppContext, ValidatorError};

/// Field checks for the email-verification code.
///
/// The value is a short-lived secret. Implementations never retain or log it.
pub trait EmailVerificationValidator: Send + Sync {
    fn otp(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
}
