use std::{future::Future, pin::Pin};

use crate::domain::models::EmailVerificationError;

/// A boxed mailer operation future, object-safe like the repository futures.
pub type MessagingFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, EmailVerificationError>> + Send + 'a>>;
