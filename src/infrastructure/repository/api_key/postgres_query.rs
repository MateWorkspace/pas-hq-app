use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::{
    Pagination,
    api_key::{CreateArgs, ListArgs, RotateArgs},
};

use super::super::shared::query::{push_name_contains_any, push_pagination};

const COLUMNS: &str = "api_keys.id, api_keys.user_id, api_keys.name, api_keys.description, api_keys.redacted, api_keys.hashed_key, api_keys.is_active, api_keys.created_at, api_keys.updated_at, api_keys.created_by, api_keys.updated_by, \
     (SELECT name FROM users WHERE users.id = api_keys.user_id) AS user_name";

fn select() -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query.push(COLUMNS).push(" FROM api_keys");
    query
}

pub(super) fn create(input: &CreateArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "INSERT INTO api_keys (user_id, name, description, redacted, hashed_key, created_by) VALUES (",
    );
    {
        let mut values = query.separated(", ");
        values.push_bind(input.user_id);
        values.push_bind(input.name.clone());
        values.push_bind(input.description.clone());
        values.push_bind(input.redacted.clone());
        values.push_bind(input.hashed_key.clone());
        values.push_bind(input.created_by);
    }
    query.push(") RETURNING ").push(COLUMNS);
    query
}

pub(super) fn find_by_id(id: i64) -> QueryBuilder<Postgres> {
    let mut query = select();
    query.push(" WHERE id = ").push_bind(id).push(" LIMIT 1");
    query
}

pub(super) fn list_by_user(user_id: i64, pagination: Pagination) -> QueryBuilder<Postgres> {
    let mut query = select();
    query
        .push(" WHERE user_id = ")
        .push_bind(user_id)
        .push(" ORDER BY name ASC, id ASC");
    push_pagination(&mut query, pagination);
    query
}

/// Rows for one user, unpaginated, so the caller can size its paginator.
pub(super) fn count_by_user(user_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT COUNT(*) FROM api_keys");
    query.push(" WHERE user_id = ").push_bind(user_id);
    query
}

/// The administrator filter half, shared by the page and its count.
fn push_all_filters(query: &mut QueryBuilder<Postgres>, filter: &ListArgs) {
    query.push(" WHERE TRUE");
    if let Some(value) = &filter.name_contains {
        push_name_contains_any(query, &["api_keys.name", "u.name"], value);
    }
}

pub(super) fn count_all(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query =
        QueryBuilder::new("SELECT COUNT(*) FROM api_keys JOIN users u ON u.id = api_keys.user_id");
    push_all_filters(&mut query, filter);
    query
}

pub(super) fn list_all(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query = select();
    query.push(" JOIN users u ON u.id = api_keys.user_id");
    push_all_filters(&mut query, filter);
    query.push(" ORDER BY u.name ASC, api_keys.name ASC, api_keys.id ASC");
    push_pagination(&mut query, filter.pagination);
    query
}

pub(super) fn hashes_by_user(user_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT hashed_key FROM api_keys WHERE user_id = ");
    query.push_bind(user_id).push(" ORDER BY id ASC");
    query
}

pub(super) fn rotate(id: i64, input: &RotateArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE api_keys SET redacted = ");
    query.push_bind(input.redacted.clone());
    query
        .push(", hashed_key = ")
        .push_bind(input.hashed_key.clone())
        .push(", updated_at = NOW(), updated_by = ")
        .push_bind(input.updated_by)
        .push(" WHERE id = ")
        .push_bind(id)
        .push(" RETURNING ")
        .push(COLUMNS);
    query
}

pub(super) fn set_active(
    id: i64,
    is_active: bool,
    updated_by: Option<i64>,
) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE api_keys SET is_active = ");
    query.push_bind(is_active);
    query
        .push(", updated_at = NOW(), updated_by = ")
        .push_bind(updated_by)
        .push(" WHERE id = ")
        .push_bind(id)
        .push(" RETURNING ")
        .push(COLUMNS);
    query
}

pub(super) fn delete(id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM api_keys WHERE id = ");
    query.push_bind(id).push(" RETURNING ").push(COLUMNS);
    query
}

pub(super) fn delete_by_user_id(user_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM api_keys WHERE user_id = ");
    query.push_bind(user_id).push(" RETURNING hashed_key");
    query
}

pub(super) fn find_auth_by_hash(hashed_key: &str) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "SELECT k.id AS api_key_id, k.is_active AS key_is_active, \
         u.id AS user_id, u.name AS user_name, u.is_active AS user_is_active, \
         u.suspended_until AS suspended_until, \
         r.id AS role_id, r.name AS role_name, r.slug AS role_slug \
         FROM api_keys k \
         JOIN users u ON u.id = k.user_id \
         JOIN roles r ON r.id = u.role_id \
         WHERE k.hashed_key = ",
    );
    query.push_bind(hashed_key.to_owned()).push(" LIMIT 1");
    query
}
