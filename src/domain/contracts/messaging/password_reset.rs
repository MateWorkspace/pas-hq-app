use std::time::Duration;

use crate::domain::models::AppContext;

use super::PasswordResetMessagingFuture;

/// Delivers a password-reset code.
///
/// Shares the SMTP relay chain with email verification but keeps its own message
/// template and error family.
pub trait PasswordResetMailer: Send + Sync {
    fn is_configured(&self) -> bool;

    fn send_code<'a>(
        &'a self,
        context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> PasswordResetMessagingFuture<'a, ()>;
}
