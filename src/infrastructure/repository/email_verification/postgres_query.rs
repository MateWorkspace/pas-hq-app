use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::email_verification::CreateArgs;

const COLUMNS: &str =
    "id, user_id, otp_hash, session_id, expires_at, sent_at, attempts, created_at, updated_at";

pub(super) fn upsert(input: &CreateArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "INSERT INTO email_verifications (user_id, otp_hash, session_id, expires_at, sent_at) VALUES (",
    );
    {
        let mut values = query.separated(", ");
        values.push_bind(input.user_id);
        values.push_bind(input.otp_hash.clone());
        values.push_bind(input.session_id.clone());
        values.push_bind(input.expires_at);
        values.push_bind(input.sent_at);
    }
    query
        .push(
            ") ON CONFLICT (user_id) DO UPDATE SET \
             otp_hash = EXCLUDED.otp_hash, \
             session_id = EXCLUDED.session_id, \
             expires_at = EXCLUDED.expires_at, \
             sent_at = EXCLUDED.sent_at, \
             attempts = 0, \
             updated_at = NOW() RETURNING ",
        )
        .push(COLUMNS);
    query
}

pub(super) fn find_by_session(session_id: &str) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query
        .push(COLUMNS)
        .push(" FROM email_verifications WHERE session_id = ")
        .push_bind(session_id.to_owned())
        .push(" LIMIT 1");
    query
}

pub(super) fn find_by_user(user_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query
        .push(COLUMNS)
        .push(" FROM email_verifications WHERE user_id = ")
        .push_bind(user_id)
        .push(" LIMIT 1");
    query
}

pub(super) fn record_failure(id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "UPDATE email_verifications SET attempts = attempts + 1, updated_at = NOW() WHERE id = ",
    );
    query.push_bind(id).push(" RETURNING attempts");
    query
}

pub(super) fn delete_by_session(session_id: &str) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM email_verifications WHERE session_id = ");
    query.push_bind(session_id.to_owned());
    query
}

pub(super) fn delete_by_user(user_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM email_verifications WHERE user_id = ");
    query.push_bind(user_id);
    query
}
