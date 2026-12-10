use std::{sync::Arc, time::Duration};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};

use crate::domain::{
    contracts::utility::Logger,
    models::{AppContext, SmtpRelay, logger::Meta},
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

    pub(crate) fn is_configured(&self) -> bool {
        !self.transports.is_empty()
    }

    pub(crate) async fn send(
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
