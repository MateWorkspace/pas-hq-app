use std::{sync::Arc, time::Duration};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Attachment, Mailbox, MultiPart, SinglePart, header::ContentType},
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

/// The PAS mark used inline in every auth-code email.
pub(crate) const PAS_LOGO_PNG: &[u8] = include_bytes!("assets/pas_logo.png");

/// Content id the HTML layouts point at with `cid:pas-logo`.
pub(crate) const PAS_LOGO_CID: &str = "pas-logo";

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
        text: String,
        html: String,
        tag: &str,
    ) -> Result<(), ()> {
        let recipient: Mailbox = to.parse().map_err(|_| ())?;
        let logo = Attachment::new_inline(PAS_LOGO_CID.to_owned()).body(
            PAS_LOGO_PNG.to_vec(),
            ContentType::parse("image/png").map_err(|_| ())?,
        );
        let related = MultiPart::related()
            .singlepart(SinglePart::html(html))
            .singlepart(logo);
        let message = Message::builder()
            .from(self.from.clone())
            .to(recipient)
            .subject(subject)
            .multipart(
                MultiPart::alternative()
                    .singlepart(SinglePart::plain(text))
                    .multipart(related),
            )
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
