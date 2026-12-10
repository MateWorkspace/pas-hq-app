use std::{future::Future, pin::Pin};

use crate::domain::models::{EmailVerificationError, PasswordResetError};

/// A boxed mailer operation future, object-safe like the repository futures.
pub type MessagingFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, EmailVerificationError>> + Send + 'a>>;

/// A boxed password-reset mail future.
pub type PasswordResetMessagingFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, PasswordResetError>> + Send + 'a>>;
