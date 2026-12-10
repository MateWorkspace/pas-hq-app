use std::{sync::Arc, time::Duration};

use crate::domain::{
    contracts::messaging::{PasswordResetMailer, PasswordResetMessagingFuture},
    models::{AppContext, PasswordResetError},
};

use super::super::SmtpSender;

/// Delivers password-reset codes through the shared relay chain.
pub struct SmtpPasswordResetMailer {
    sender: Arc<SmtpSender>,
}

impl SmtpPasswordResetMailer {
    pub fn new(sender: Arc<SmtpSender>) -> Self {
        Self { sender }
    }
}

impl PasswordResetMailer for SmtpPasswordResetMailer {
    fn is_configured(&self) -> bool {
        self.sender.is_configured()
    }

    fn send_code<'a>(
        &'a self,
        context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> PasswordResetMessagingFuture<'a, ()> {
        Box::pin(async move {
            let minutes = expires_in.as_secs().div_ceil(60).max(1);
            let text = format!(
                "Your password reset code is {code}.\n\n\
                 It expires in {minutes} minute(s).\n\n\
                 If you did not request a password reset, you can ignore this email."
            );
            let html = super::html_layout::render(code, expires_in);

            self.sender
                .send(
                    context,
                    to,
                    "Reset your password",
                    text,
                    html,
                    "infrastructure/messaging/password_reset/send",
                )
                .await
                .map_err(|_| PasswordResetError::DeliveryFailed)
        })
    }
}

pub struct DisabledPasswordResetMailer;

impl PasswordResetMailer for DisabledPasswordResetMailer {
    fn is_configured(&self) -> bool {
        false
    }

    fn send_code<'a>(
        &'a self,
        _context: &'a AppContext,
        _to: &'a str,
        _code: &'a str,
        _expires_in: Duration,
    ) -> PasswordResetMessagingFuture<'a, ()> {
        Box::pin(async { Err(PasswordResetError::NotConfigured) })
    }
}
