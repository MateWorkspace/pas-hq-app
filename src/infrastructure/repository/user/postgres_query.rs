use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::user::{CreateArgs, ListArgs, UpdateArgs};

use super::super::shared::query::{push_name_contains, push_pagination};

const COLUMNS: &str = "id, role_id, name, bio, avatar_path, is_active, suspended_until, created_at, updated_at, created_by, updated_by";

fn select() -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query.push(COLUMNS).push(" FROM users");
    query
}

pub(super) fn create(input: &CreateArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "INSERT INTO users (role_id, name, bio, avatar_path, is_active, created_by) VALUES (",
    );
    {
        let mut values = query.separated(", ");
        values.push_bind(input.role_id);
        values.push_bind(input.name.clone());
        values.push_bind(input.bio.clone());
        values.push_bind(input.avatar_path.clone());
        values.push_bind(input.is_active);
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

/// The filter half of a list query, shared by the page and its count.
///
/// Both builders call this so a filter can never exist in one and not the other;
/// a count that disagrees with its page makes the pagination lie.
fn push_filters(query: &mut QueryBuilder<Postgres>, filter: &ListArgs) {
    query.push(" WHERE TRUE");
    if let Some(value) = filter.role_id {
        query.push(" AND role_id = ").push_bind(value);
    }
    if let Some(value) = filter.is_active {
        query.push(" AND is_active = ").push_bind(value);
    }
    if let Some(value) = &filter.name_contains {
        push_name_contains(query, "name", value);
    }
}

pub(super) fn list(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query = select();
    push_filters(&mut query, filter);
    query.push(" ORDER BY name ASC, id ASC");
    push_pagination(&mut query, filter.pagination);
    query
}

/// How many rows the same filter matches, ignoring pagination.
pub(super) fn count(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT COUNT(*) FROM users");
    push_filters(&mut query, filter);
    query
}

pub(super) fn update(id: i64, input: &UpdateArgs) -> QueryBuilder<Postgres> {
    if input.role_id.is_none()
        && input.name.is_none()
        && input.bio.is_none()
        && input.avatar_path.is_none()
        && !input.clear_avatar_path
        && input.is_active.is_none()
        && input.suspended_until.is_none()
        && !input.clear_suspended_until
    {
        return find_by_id(id);
    }

    let mut query = QueryBuilder::new("UPDATE users SET ");
    {
        let mut sets = query.separated(", ");
        if let Some(value) = input.role_id {
            sets.push("role_id = ").push_bind_unseparated(value);
        }
        if let Some(value) = &input.name {
            sets.push("name = ").push_bind_unseparated(value.clone());
        }
        if let Some(value) = &input.bio {
            sets.push("bio = ").push_bind_unseparated(value.clone());
        }
        if input.clear_avatar_path {
            sets.push("avatar_path = NULL");
        } else if let Some(value) = &input.avatar_path {
            sets.push("avatar_path = ")
                .push_bind_unseparated(value.clone());
        }
        if let Some(value) = input.is_active {
            sets.push("is_active = ").push_bind_unseparated(value);
        }
        if input.clear_suspended_until {
            sets.push("suspended_until = NULL");
        } else if let Some(value) = input.suspended_until {
            sets.push("suspended_until = ").push_bind_unseparated(value);
        }
        sets.push("updated_at = NOW()");
        sets.push("updated_by = ")
            .push_bind_unseparated(input.updated_by);
    }
    query
        .push(" WHERE id = ")
        .push_bind(id)
        .push(" RETURNING ")
        .push(COLUMNS);
    query
}

pub(super) fn delete(id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM users WHERE id = ");
    query.push_bind(id);
    query
}
