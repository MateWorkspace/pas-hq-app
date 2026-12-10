use std::fmt;

use chrono::{DateTime, Utc};

/// One active email-verification challenge.
///
/// Only the keyed digest of the code is stored; `Debug` omits it. The session id is
/// the opaque value the browser submits with the code.
#[derive(Clone, Eq, PartialEq)]
pub struct EmailVerification {
    pub id: i64,
    pub user_id: i64,
    pub otp_hash: String,
    pub session_id: String,
    pub expires_at: DateTime<Utc>,
    pub sent_at: DateTime<Utc>,
    pub attempts: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl fmt::Debug for EmailVerification {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EmailVerification")
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("session_id", &self.session_id)
            .field("expires_at", &self.expires_at)
            .field("sent_at", &self.sent_at)
            .field("attempts", &self.attempts)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish_non_exhaustive()
    }
}
