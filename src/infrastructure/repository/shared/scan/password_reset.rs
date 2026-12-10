use sqlx::{Row, postgres::PgRow};

use crate::domain::models::entity::PasswordReset;

pub(crate) fn decode(row: &PgRow) -> Result<PasswordReset, sqlx::Error> {
    Ok(PasswordReset {
        id: row.try_get("id")?,
        user_id: row.try_get("user_id")?,
        otp_hash: row.try_get("otp_hash")?,
        session_id: row.try_get("session_id")?,
        expires_at: row.try_get("expires_at")?,
        sent_at: row.try_get("sent_at")?,
        attempts: row.try_get("attempts")?,
        verified_at: row.try_get("verified_at")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}
