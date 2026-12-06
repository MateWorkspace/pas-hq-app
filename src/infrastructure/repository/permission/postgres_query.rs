use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::permission::ListArgs;

use super::super::shared::query::{push_name_contains_any, push_pagination};

const COLUMNS: &str = "id, slug, name, description, created_at";

fn select() -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query.push(COLUMNS).push(" FROM permissions");
    query
}

pub(super) fn find_by_id(id: i64) -> QueryBuilder<Postgres> {
    let mut query = select();
    query.push(" WHERE id = ").push_bind(id).push(" LIMIT 1");
    query
}

pub(super) fn find_by_slug(slug: &str) -> QueryBuilder<Postgres> {
    let mut query = select();
    query
        .push(" WHERE slug = ")
        .push_bind(slug.to_owned())
        .push(" LIMIT 1");
    query
}

/// The filter half, shared by the page and its count so they cannot drift.
fn push_filters(query: &mut QueryBuilder<Postgres>, filter: &ListArgs) {
    query.push(" WHERE TRUE");
    /*
     * One box serves the name and the slug.
     *
     * A permission is known by both — `Create products` and `product:create` —
     * and a reader searching for either is looking for the same row, so the term
     * is matched against both rather than forcing them to guess which field.
     */
    if let Some(value) = &filter.name_contains {
        push_name_contains_any(query, &["name", "slug"], value);
    }
}

pub(super) fn list(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query = select();
    push_filters(&mut query, filter);
    query.push(" ORDER BY name ASC, id ASC");
    push_pagination(&mut query, filter.pagination);
    query
}

pub(super) fn list_by_slugs(slugs: Vec<String>) -> QueryBuilder<Postgres> {
    let mut query = select();
    query.push(" WHERE slug = ANY(").push_bind(slugs).push(")");
    query
}

pub(super) fn count(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT COUNT(*) FROM permissions");
    push_filters(&mut query, filter);
    query
}
