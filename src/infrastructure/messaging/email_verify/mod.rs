use std::{error::Error as StdError, fmt, sync::Arc};

use lettre::message::Mailbox;

use crate::domain::{contracts::messaging::EmailVerificationMailer, models::AppEnv};

use smtp::{DisabledEmailVerificationMailer, SmtpEmailVerificationMailer};

mod smtp;

/// A relay could not be turned into a transport.
///
/// Deliberately carries no host, credential, or source details: startup logs are
/// not the place for SMTP configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MailerBuildError {
    InvalidFrom,
    Transport,
}

impl fmt::Display for MailerBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidFrom => "the SMTP from address is invalid",
            Self::Transport => "an SMTP relay could not be prepared",
        })
    }
}

impl StdError for MailerBuildError {}

/// Build the configured mailer, or the disabled adapter when SMTP is absent.
pub fn build(
    env: &AppEnv,
    logger: Arc<dyn crate::domain::contracts::utility::Logger>,
) -> Result<Arc<dyn EmailVerificationMailer>, MailerBuildError> {
    if !env.email_verification_enabled() {
        return Ok(Arc::new(DisabledEmailVerificationMailer));
    }

    let from: Mailbox = env
        .smtp_from
        .parse()
        .map_err(|_| MailerBuildError::InvalidFrom)?;

    let mailer = SmtpEmailVerificationMailer::new(&env.smtp_relays, from, logger)?;
    Ok(Arc::new(mailer))
}
