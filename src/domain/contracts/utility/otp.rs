use crate::domain::models::EmailVerificationError;

/// A generated verification code and the values derived from it.
///
/// `code` is shown to the account owner once, in the email. Only `hash` and
/// `session_id` are persisted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedOtp {
    pub code: String,
    pub hash: String,
    pub session_id: String,
}

/// Short-lived email-verification code generation and hashing.
///
/// The code has low entropy by nature, so implementations hash it with a
/// server-side secret rather than a bare digest.
pub trait Otp: Send + Sync {
    fn generate(&self) -> Result<GeneratedOtp, EmailVerificationError>;

    fn hash(&self, code: &str) -> Result<String, EmailVerificationError>;

    /// True when the value has the expected six-digit shape.
    fn is_well_formed(&self, code: &str) -> bool;
}
