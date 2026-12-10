use std::fmt;

use chrono::{DateTime, Utc};

use crate::domain::{
    contracts::utility::DbExecutor,
    models::{AppContext, entity::BaseAuth},
};

use super::RepositoryFuture;

/// Persistence for username/password credentials.
///
/// Each user has at most one credential record. A duplicate username, email,
/// phone, or user link is reported as `BASE_AUTH_USERNAME_CONFLICT`,
/// `BASE_AUTH_EMAIL_CONFLICT`, `BASE_AUTH_PHONE_CONFLICT`, or
/// `BASE_AUTH_USER_CONFLICT`; a missing record is `BASE_AUTH_NOT_FOUND`.
/// Implementations never log the password hash.
pub trait BaseAuthRepository: Send + Sync {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, BaseAuth>;

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>>;

    fn find_by_user_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>>;

    /// Resolve a sign-in identifier: username, verified email, or verified phone.
    ///
    /// Email matching is case-insensitive. Phone matching accepts the stored
    /// `ISO+dial` form, an international `+…` form, or a national form with a
    /// leading zero. An unverified contact is never a login identifier.
    fn find_by_login<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>>;

    /// Resolve a password-reset identifier: username or verified email only.
    ///
    /// Phone is deliberately not a recovery identifier here.
    fn find_for_password_reset<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>>;

    fn update<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, BaseAuth>;

    /// Store a fresh verification challenge, replacing any previous one.
    fn set_email_otp<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        input: SetEmailOtpArgs,
    ) -> RepositoryFuture<'a, BaseAuth>;

    /// Increment the failed-attempt count and return the new value.
    fn record_email_otp_failure<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, i32>;

    /// Discard the active challenge without changing the verified flag.
    fn clear_email_otp<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth>;

    /// Mark the email verified and discard the challenge in one write.
    fn mark_email_verified<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth>;

    fn delete<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, ()>;
}

#[derive(Clone, Eq, PartialEq)]
pub struct CreateArgs {
    pub user_id: i64,
    pub username: String,
    pub password_hash: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub created_by: Option<i64>,
}

/// Fields left `None` are unchanged.
///
/// `email` and `phone` are nullable in the schema, so `None` cannot mean both
/// "leave it" and "clear it". The `clear_` flags carry the second meaning, the same
/// way `clear_suspended_until` does on a user: an absent value and an emptied field
/// are different requests.
#[derive(Clone, Eq, PartialEq)]
pub struct SetEmailOtpArgs {
    pub hashed_code: String,
    pub session_id: String,
    pub expires_at: DateTime<Utc>,
    pub sent_at: DateTime<Utc>,
    pub updated_by: Option<i64>,
}

impl fmt::Debug for SetEmailOtpArgs {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SetEmailOtpArgs")
            .field("session_id", &self.session_id)
            .field("expires_at", &self.expires_at)
            .field("sent_at", &self.sent_at)
            .field("updated_by", &self.updated_by)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Eq, PartialEq)]
pub struct UpdateArgs {
    pub username: Option<String>,
    pub password_hash: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub clear_email: bool,
    pub clear_phone: bool,
    pub is_email_verified: Option<bool>,
    pub is_phone_verified: Option<bool>,
    pub updated_by: Option<i64>,
}

impl fmt::Debug for CreateArgs {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CreateArgs")
            .field("user_id", &self.user_id)
            .field("username", &self.username)
            .field("email", &self.email)
            .field("phone", &self.phone)
            .field("created_by", &self.created_by)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for UpdateArgs {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UpdateArgs")
            .field("username", &self.username)
            .field("email", &self.email)
            .field("phone", &self.phone)
            .field("clear_email", &self.clear_email)
            .field("clear_phone", &self.clear_phone)
            .field("is_email_verified", &self.is_email_verified)
            .field("is_phone_verified", &self.is_phone_verified)
            .field("updated_by", &self.updated_by)
            .finish_non_exhaustive()
    }
}
