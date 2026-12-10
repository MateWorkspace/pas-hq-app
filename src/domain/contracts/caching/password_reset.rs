use chrono::{DateTime, Utc};

use crate::domain::models::AppContext;

use super::CacheFuture;

/// The active password-reset challenge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PasswordResetState {
    pub session_id: String,
    pub otp_hash: String,
    pub expires_at: DateTime<Utc>,
    pub sent_at: DateTime<Utc>,
    pub attempts: i32,
    pub verified_at: Option<DateTime<Utc>>,
}

/// Caches a password-reset challenge by session id.
pub trait PasswordResetCache: Send + Sync {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        session_id: &'a str,
    ) -> CacheFuture<'a, Option<PasswordResetState>>;

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        session_id: &'a str,
        state: &'a PasswordResetState,
    ) -> CacheFuture<'a, ()>;

    fn remove<'a>(&'a self, context: &'a AppContext, session_id: &'a str) -> CacheFuture<'a, ()>;
}
