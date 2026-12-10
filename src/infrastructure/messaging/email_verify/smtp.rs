use std::{sync::Arc, time::Duration};

use crate::domain::{
    contracts::messaging::{EmailVerificationMailer, MessagingFuture},
    models::{AppContext, EmailVerificationError},
};

use super::super::SmtpSender;

/// Delivers email-verification codes.
pub struct SmtpEmailVerificationMailer {
    sender: Arc<SmtpSender>,
}

impl SmtpEmailVerificationMailer {
    pub fn new(sender: Arc<SmtpSender>) -> Self {
        Self { sender }
    }
}

impl EmailVerificationMailer for SmtpEmailVerificationMailer {
    fn is_configured(&self) -> bool {
        self.sender.is_configured()
    }

    fn send_code<'a>(
        &'a self,
        context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> MessagingFuture<'a, ()> {
        Box::pin(async move {
            let minutes = expires_in.as_secs().div_ceil(60).max(1);
            let text = format!(
                "Your email verification code is {code}.\n\n\
                 It expires in {minutes} minute(s).\n\n\
                 If you did not request this code, you can ignore this email."
            );
            let html = super::html_layout::render(code, expires_in);

            self.sender
                .send(
                    context,
                    to,
                    "Verify your email address",
                    text,
                    html,
                    "infrastructure/messaging/email_verify/send",
                )
                .await
                .map_err(|_| EmailVerificationError::DeliveryFailed)
        })
    }
}

/// A mailer that reports the capability as unavailable without touching the network.
pub struct DisabledEmailVerificationMailer;

impl EmailVerificationMailer for DisabledEmailVerificationMailer {
    fn is_configured(&self) -> bool {
        false
    }

    fn send_code<'a>(
        &'a self,
        _context: &'a AppContext,
        _to: &'a str,
        _code: &'a str,
        _expires_in: Duration,
    ) -> MessagingFuture<'a, ()> {
        Box::pin(async { Err(EmailVerificationError::NotConfigured) })
    }
}
