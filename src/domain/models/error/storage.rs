use std::{error::Error as StdError, fmt};

/// Object-storage failures with stable diagnostic codes.
///
/// Variants carry no bucket, key, or driver text: a key identifies a user's object,
/// and a driver error can echo a signed URL. The distinction that matters is
/// "the store refused this" versus "the store is unreachable" — one is a bug, the
/// other may pass on retry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageError {
    /// Object storage was never configured for this deployment.
    NotConfigured,
    /// The object could not be stored.
    WriteFailed,
    /// The object could not be removed.
    RemoveFailed,
    /// A readable URL could not be produced.
    PresignFailed,
}

impl StorageError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotConfigured => "STORAGE_NOT_CONFIGURED",
            Self::WriteFailed => "STORAGE_WRITE_FAILED",
            Self::RemoveFailed => "STORAGE_REMOVE_FAILED",
            Self::PresignFailed => "STORAGE_PRESIGN_FAILED",
        }
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotConfigured => "object storage is not configured",
            Self::WriteFailed => "object could not be stored",
            Self::RemoveFailed => "object could not be removed",
            Self::PresignFailed => "object URL could not be presigned",
        })
    }
}

impl StdError for StorageError {}
