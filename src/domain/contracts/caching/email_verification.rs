use chrono::{DateTime, Utc};

use crate::domain::models::AppContext;

use super::CacheFuture;

/// The active email-verification challenge.
///
/// The database remains authoritative; this projection exists so a send can check
/// the resend interval and a verify can avoid re-reading the same fields.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmailVerificationState {
    pub session_id: String,
    pub hashed_code: String,
    pub expires_at: DateTime<Utc>,
    pub sent_at: DateTime<Utc>,
    pub attempts: i32,
}

/// Caches the active email-verification challenge by user id.
pub trait EmailVerificationCache: Send + Sync {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        user_id: i64,
    ) -> CacheFuture<'a, Option<EmailVerificationState>>;

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        user_id: i64,
        state: &'a EmailVerificationState,
    ) -> CacheFuture<'a, ()>;

    fn remove<'a>(&'a self, context: &'a AppContext, user_id: i64) -> CacheFuture<'a, ()>;
}
