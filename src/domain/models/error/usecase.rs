use std::{error::Error as StdError, fmt};

use crate::domain::contracts::caching::ImageScope;

use super::{
    ApiKeyError, EmailVerificationError, PasswordError, PasswordResetError, RepositoryError,
    StorageError, TokenError, ValidatorError,
};

/// Application failures preserve the classification of the capability that failed.
#[derive(Debug)]
pub enum UsecaseError {
    Validation(ValidatorError),
    Repository(RepositoryError),
    Password(PasswordError),
    Token(TokenError),
    ApiKey(ApiKeyError),
    EmailVerification(EmailVerificationError),
    PasswordReset(PasswordResetError),
    Storage(StorageError),
    Forbidden,
    Unauthorized,
    Database(sqlx::Error),
    /// A design change would delete live SKUs and the caller did not confirm it.
    ///
    /// Carries the count so the refusal can say how many would go; the deletion
    /// itself stays the caller's decision, taken explicitly.
    SkuDeletionRefused {
        removing: usize,
    },
    /// A variant has no selectable values, so no combination can be built from it.
    VariantHasNoSelections,
    /// A gallery is already full, so the upload is refused.
    ///
    /// Carries the limit so the sentence can name it; the scope decides whether it
    /// is a product gallery or a SKU's.
    ImageLimitReached {
        scope: ImageScope,
        limit: u64,
    },
    /// No currency provider answered, so a conversion cannot be made honestly.
    ///
    /// Carries the pair so the refusal names the direction; the caller must not guess
    /// a rate.
    ExchangeRateUnavailable {
        from: String,
        to: String,
    },
}

impl UsecaseError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Validation(error) => error.code(),
            Self::Repository(error) => error.code(),
            Self::Password(error) => error.code(),
            Self::Token(error) => error.code(),
            Self::ApiKey(error) => error.code(),
            Self::EmailVerification(error) => error.code(),
            Self::PasswordReset(error) => error.code(),
            Self::Storage(error) => error.code(),
            Self::Forbidden => "FORBIDDEN",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::Database(_) => "DATABASE_FAILURE",
            Self::SkuDeletionRefused { .. } => "SKU_DELETION_REFUSED",
            Self::VariantHasNoSelections => "VARIANT_HAS_NO_SELECTIONS",
            Self::ImageLimitReached { .. } => "IMAGE_LIMIT_REACHED",
            Self::ExchangeRateUnavailable { .. } => "EXCHANGE_RATE_UNAVAILABLE",
        }
    }
}

impl fmt::Display for UsecaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validation(error) => error.fmt(formatter),
            Self::Repository(error) => error.fmt(formatter),
            Self::Password(error) => error.fmt(formatter),
            Self::Token(error) => error.fmt(formatter),
            Self::ApiKey(error) => error.fmt(formatter),
            Self::EmailVerification(error) => error.fmt(formatter),
            Self::PasswordReset(error) => error.fmt(formatter),
            Self::Storage(error) => error.fmt(formatter),
            Self::Forbidden => formatter.write_str("permission is required for this operation"),
            Self::Unauthorized => formatter.write_str("the request is not authenticated"),
            Self::Database(error) => write!(formatter, "database operation failed: {error}"),
            Self::SkuDeletionRefused { removing } => {
                write!(formatter, "this change would delete {removing} SKUs")
            }
            Self::VariantHasNoSelections => {
                formatter.write_str("the variant has no selections, so no SKUs can be built")
            }
            Self::ImageLimitReached { scope, limit } => write!(
                formatter,
                "a {} gallery holds at most {limit} pictures",
                scope.label()
            ),
            Self::ExchangeRateUnavailable { from, to } => {
                write!(
                    formatter,
                    "no exchange rate is available for {from} to {to}"
                )
            }
        }
    }
}

impl StdError for UsecaseError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Validation(error) => Some(error),
            Self::Repository(error) => Some(error),
            Self::Password(error) => Some(error),
            Self::Token(error) => Some(error),
            Self::ApiKey(error) => Some(error),
            Self::EmailVerification(error) => Some(error),
            Self::PasswordReset(error) => Some(error),
            Self::VariantHasNoSelections
            | Self::SkuDeletionRefused { .. }
            | Self::ImageLimitReached { .. }
            | Self::ExchangeRateUnavailable { .. } => None,
            Self::Storage(error) => Some(error),
            Self::Database(error) => Some(error),
            Self::Forbidden | Self::Unauthorized => None,
        }
    }
}

impl From<ValidatorError> for UsecaseError {
    fn from(error: ValidatorError) -> Self {
        Self::Validation(error)
    }
}

impl From<RepositoryError> for UsecaseError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

impl From<PasswordError> for UsecaseError {
    fn from(error: PasswordError) -> Self {
        Self::Password(error)
    }
}

impl From<TokenError> for UsecaseError {
    fn from(error: TokenError) -> Self {
        Self::Token(error)
    }
}

impl From<ApiKeyError> for UsecaseError {
    fn from(error: ApiKeyError) -> Self {
        Self::ApiKey(error)
    }
}

impl From<EmailVerificationError> for UsecaseError {
    fn from(error: EmailVerificationError) -> Self {
        Self::EmailVerification(error)
    }
}

impl From<PasswordResetError> for UsecaseError {
    fn from(error: PasswordResetError) -> Self {
        Self::PasswordReset(error)
    }
}

impl From<StorageError> for UsecaseError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

impl From<sqlx::Error> for UsecaseError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}
