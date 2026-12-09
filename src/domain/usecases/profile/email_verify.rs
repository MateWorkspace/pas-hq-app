use chrono::{DateTime, Utc};

use crate::domain::models::AppContext;

use super::super::UsecaseFuture;

/// A signed-in person verifying their own email address.
///
/// The target is always the context's actor, so no permission guard applies.
pub trait ManageEmailVerification: Send + Sync {
    fn send_email_verification<'a>(
        &'a self,
        context: &'a AppContext,
    ) -> UsecaseFuture<'a, EmailVerificationChallenge>;

    fn verify_email<'a>(
        &'a self,
        context: &'a AppContext,
        input: VerifyEmail,
    ) -> UsecaseFuture<'a, ()>;
}

/// The code that was sent and how long the caller may keep using it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmailVerificationChallenge {
    pub email: String,
    pub session_id: String,
    pub expires_at: DateTime<Utc>,
    pub expires_in_seconds: u64,
    pub resend_after_seconds: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifyEmail {
    pub session_id: String,
    pub otp: String,
}
