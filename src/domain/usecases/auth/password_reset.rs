use chrono::{DateTime, Utc};

use crate::domain::models::AppContext;

use super::super::UsecaseFuture;

/// Unauthenticated password recovery through a code mailed to a verified address.
pub trait PasswordReset: Send + Sync {
    /// Start a reset by username or verified email.
    fn request_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: RequestPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge>;

    /// Replace an existing challenge with a fresh code.
    fn resend_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: ResendPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge>;

    /// Verify the code and authorise the password step.
    fn verify_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: VerifyPasswordReset,
    ) -> UsecaseFuture<'a, ()>;

    /// Set the new password after a successful verification.
    fn complete_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: CompletePasswordReset,
    ) -> UsecaseFuture<'a, ()>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestPasswordReset {
    pub identifier: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResendPasswordReset {
    pub session_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifyPasswordReset {
    pub session_id: String,
    pub otp: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompletePasswordReset {
    pub session_id: String,
    pub new_password: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PasswordResetChallenge {
    /// Masked address; the full address never leaves the backend.
    pub email_hint: String,
    pub session_id: String,
    pub expires_at: DateTime<Utc>,
    pub expires_in_seconds: u64,
    pub resend_after_seconds: u64,
}
