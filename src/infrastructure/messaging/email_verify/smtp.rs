use std::{sync::Arc, time::Duration};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};

use crate::domain::{
    contracts::{
        messaging::{EmailVerificationMailer, MessagingFuture},
        utility::Logger,
    },
    models::{AppContext, EmailVerificationError, SmtpRelay, logger::Meta},
};

use super::MailerBuildError;

/// A single SMTP send timeout. The dashboard gives an action 15 seconds, so the
/// primary plus fallback must fit comfortably inside that.
const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// Delivers verification codes through the configured relays in order.
pub struct SmtpEmailVerificationMailer {
    transports: Vec<AsyncSmtpTransport<Tokio1Executor>>,
    from: Mailbox,
    logger: Arc<dyn Logger>,
}

impl SmtpEmailVerificationMailer {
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
}

impl EmailVerificationMailer for SmtpEmailVerificationMailer {
    fn is_configured(&self) -> bool {
        !self.transports.is_empty()
    }

    fn send_code<'a>(
        &'a self,
        context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> MessagingFuture<'a, ()> {
        Box::pin(async move {
            let recipient: Mailbox = to
                .parse()
                .map_err(|_| EmailVerificationError::DeliveryFailed)?;
            let minutes = expires_in.as_secs().div_ceil(60).max(1);
            let body = format!(
                "Your email verification code is {code}.\n\n\
                 It expires in {minutes} minute(s).\n\n\
                 If you did not request this code, you can ignore this email."
            );
            let message = Message::builder()
                .from(self.from.clone())
                .to(recipient)
                .subject("Verify your email address")
                .header(ContentType::TEXT_PLAIN)
                .body(body)
                .map_err(|_| EmailVerificationError::DeliveryFailed)?;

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
                            "infrastructure/messaging/email_verify/send",
                            &format!("SMTP relay rejected the verification email: {error}"),
                            Some(&meta),
                        );
                    }
                }
            }

            Err(EmailVerificationError::DeliveryFailed)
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
