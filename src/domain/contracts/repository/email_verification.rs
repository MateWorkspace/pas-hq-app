use chrono::{DateTime, Utc};

use crate::domain::{
    contracts::utility::DbExecutor,
    models::{AppContext, entity::EmailVerification},
};

use super::RepositoryFuture;

/// Persistence for active email-verification challenges.
///
/// A user has at most one row; sending again replaces it. A missing session is
/// reported as `None`.
pub trait EmailVerificationRepository: Send + Sync {
    fn upsert<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, EmailVerification>;

    fn find_by_session<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, Option<EmailVerification>>;

    fn find_by_user<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<EmailVerification>>;

    fn record_failure<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, i32>;

    fn delete_by_session<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, ()>;

    fn delete_by_user<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
    ) -> RepositoryFuture<'a, ()>;
}

#[derive(Clone, Eq, PartialEq)]
pub struct CreateArgs {
    pub user_id: i64,
    pub otp_hash: String,
    pub session_id: String,
    pub expires_at: DateTime<Utc>,
    pub sent_at: DateTime<Utc>,
}

impl std::fmt::Debug for CreateArgs {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateArgs")
            .field("user_id", &self.user_id)
            .field("session_id", &self.session_id)
            .field("expires_at", &self.expires_at)
            .field("sent_at", &self.sent_at)
            .finish_non_exhaustive()
    }
}
