use sqlx::{Row, postgres::PgRow};

use crate::domain::models::entity::EmailVerification;

pub(crate) fn decode(row: &PgRow) -> Result<EmailVerification, sqlx::Error> {
    Ok(EmailVerification {
        id: row.try_get("id")?,
        user_id: row.try_get("user_id")?,
        otp_hash: row.try_get("otp_hash")?,
        session_id: row.try_get("session_id")?,
        expires_at: row.try_get("expires_at")?,
        sent_at: row.try_get("sent_at")?,
        attempts: row.try_get("attempts")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}
