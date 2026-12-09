use std::time::Duration;

use crate::domain::models::AppContext;

use super::MessagingFuture;

/// Delivers the email-verification code.
///
/// Implementations own their relay credentials and fallback order. They never log
/// the code, the recipient, or a credential.
pub trait EmailVerificationMailer: Send + Sync {
    /// True when at least one relay is configured.
    fn is_configured(&self) -> bool;

    fn send_code<'a>(
        &'a self,
        context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> MessagingFuture<'a, ()>;
}
