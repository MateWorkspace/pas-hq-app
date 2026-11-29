use std::{future::Future, pin::Pin};

use crate::domain::models::error::StorageError;

/// An object-storage operation future that can be used through trait objects.
pub type StorageFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, StorageError>> + Send + 'a>>;
