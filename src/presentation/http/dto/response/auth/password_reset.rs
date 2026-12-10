use serde::Serialize;

use crate::domain::usecases::auth::password_reset::PasswordResetChallenge;

/// A reset code was sent. The full address never leaves the backend.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PasswordResetChallengeResponse {
    pub email_hint: String,
    pub session_id: String,
    pub expires_at: String,
    pub expires_in_seconds: u64,
    pub resend_after_seconds: u64,
}

impl From<PasswordResetChallenge> for PasswordResetChallengeResponse {
    fn from(value: PasswordResetChallenge) -> Self {
        Self {
            email_hint: value.email_hint,
            session_id: value.session_id,
            expires_at: value.expires_at.to_rfc3339(),
            expires_in_seconds: value.expires_in_seconds,
            resend_after_seconds: value.resend_after_seconds,
        }
    }
}
