use std::{sync::Arc, time::Duration};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};

use crate::domain::{
    contracts::{
        messaging::{
            EmailVerificationMailer, MessagingFuture, PasswordResetMailer,
            PasswordResetMessagingFuture,
        },
        utility::Logger,
    },
    models::{AppContext, EmailVerificationError, PasswordResetError, SmtpRelay, logger::Meta},
};

use super::MailerBuildError;

/// A single SMTP send timeout. The dashboard gives an action 15 seconds, so the
/// primary plus fallback must fit comfortably inside that.
const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// The relay chain shared by every mail template.
pub struct SmtpSender {
    transports: Vec<AsyncSmtpTransport<Tokio1Executor>>,
    from: Mailbox,
    logger: Arc<dyn Logger>,
}

impl SmtpSender {
    pub fn new(
        relays: &[SmtpRelay],
        from: Mailbox,
        logger: Arc<dyn Logger>,
    ) -> Result<Self, MailerBuildError> {
        let mut transports = Vec::with_capacity(relays.len());

        for relay in relays {
            let builder = if relay.port == 465 {
                AsyncSmtpTransport::<Tokio1Executor>::relay(&relay.server)
            } else {
                AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&relay.server)
            }
            .map_err(|_| MailerBuildError::Transport)?;

            transports.push(
                builder
                    .port(relay.port)
                    .credentials(Credentials::new(
                        relay.login.clone(),
                        relay.password.clone(),
                    ))
                    .timeout(Some(SEND_TIMEOUT))
                    .build(),
            );
        }

        Ok(Self {
            transports,
            from,
            logger,
        })
    }

    fn is_configured(&self) -> bool {
        !self.transports.is_empty()
    }

    async fn send(
        &self,
        context: &AppContext,
        to: &str,
        subject: &str,
        body: String,
        tag: &str,
    ) -> Result<(), ()> {
        let recipient: Mailbox = to.parse().map_err(|_| ())?;
        let message = Message::builder()
            .from(self.from.clone())
            .to(recipient)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body)
            .map_err(|_| ())?;

        for (index, transport) in self.transports.iter().enumerate() {
            match transport.send(message.clone()).await {
                Ok(_) => return Ok(()),
                Err(error) => {
                    let meta = Meta::from([
                        (
                            "relay".into(),
                            u64::try_from(index).unwrap_or(u64::MAX).into(),
                        ),
                        ("error_code".into(), "EMAIL_SMTP_RELAY_FAILED".into()),
                    ]);
                    self.logger.warn(
                        context,
                        tag,
                        &format!("SMTP relay rejected the email: {error}"),
                        Some(&meta),
                    );
                }
            }
        }

        Err(())
    }
}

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
            let body = format!(
                "Your email verification code is {code}.\n\n\
                 It expires in {minutes} minute(s).\n\n\
                 If you did not request this code, you can ignore this email."
            );

            self.sender
                .send(
                    context,
                    to,
                    "Verify your email address",
                    body,
                    "infrastructure/messaging/email_verify/send",
                )
                .await
                .map_err(|_| EmailVerificationError::DeliveryFailed)
        })
    }
}

/// Delivers password-reset codes through the same relay chain.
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
            let body = format!(
                "Your password reset code is {code}.\n\n\
                 It expires in {minutes} minute(s).\n\n\
                 If you did not request a password reset, you can ignore this email."
            );

            self.sender
                .send(
                    context,
                    to,
                    "Reset your password",
                    body,
                    "infrastructure/messaging/password_reset/send",
                )
                .await
                .map_err(|_| PasswordResetError::DeliveryFailed)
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
