use std::{error::Error as StdError, fmt, sync::Arc};

use lettre::message::Mailbox;

use crate::domain::{
    contracts::{
        messaging::{EmailVerificationMailer, PasswordResetMailer},
        utility::Logger,
    },
    models::AppEnv,
};

pub mod email_verify;
pub mod password_reset;

mod smtp;

pub use smtp::SmtpSender;

use email_verify::{DisabledEmailVerificationMailer, SmtpEmailVerificationMailer};
use password_reset::{DisabledPasswordResetMailer, SmtpPasswordResetMailer};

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

/// Every mail template the auth flows need, over one relay chain.
pub struct Mailers {
    pub email_verification: Arc<dyn EmailVerificationMailer>,
    pub password_reset: Arc<dyn PasswordResetMailer>,
}

/// Build the configured mailers, or the disabled adapters when SMTP is absent.
pub fn build(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Mailers, MailerBuildError> {
    if !env.email_verification_enabled() {
        return Ok(Mailers {
            email_verification: Arc::new(DisabledEmailVerificationMailer),
            password_reset: Arc::new(DisabledPasswordResetMailer),
        });
    }

    let from: Mailbox = env
        .smtp_from
        .parse()
        .map_err(|_| MailerBuildError::InvalidFrom)?;
    let sender = Arc::new(SmtpSender::new(&env.smtp_relays, from, logger)?);

    Ok(Mailers {
        email_verification: Arc::new(SmtpEmailVerificationMailer::new(Arc::clone(&sender))),
        password_reset: Arc::new(SmtpPasswordResetMailer::new(sender)),
    })
}
