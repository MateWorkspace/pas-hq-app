use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::product::{CreateArgs, ListArgs, UpdateArgs};

use super::super::shared::query::{push_name_contains, push_name_contains_any, push_pagination};

/// The product's own columns, plus whether any price names one of its SKUs.
///
/// The flag rides along with every read so the edit form can show the currency as
/// locked without a second request. It is a correlated `EXISTS`, which is cheap for
/// one row and a page of rows because `product_skus.product_id` is indexed.
const COLUMNS: &str = "id, brand, model, manufacturer, description, code, currency, \
    EXISTS (SELECT 1 FROM prices p JOIN product_skus s ON s.id = p.sku_id WHERE s.product_id = products.id) AS has_prices, \
    NOT EXISTS (SELECT 1 FROM product_skus a WHERE a.product_id = products.id AND a.is_active = TRUE AND NOT EXISTS (SELECT 1 FROM prices p WHERE p.sku_id = a.id AND p.location_id IS NULL)) AS prices_complete, \
    created_at, updated_at, created_by, updated_by";

fn select() -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query.push(COLUMNS).push(" FROM products");
    query
}

pub(super) fn create(input: &CreateArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "INSERT INTO products (brand, model, manufacturer, description, code, currency, created_by) VALUES (",
    );
    {
        let mut values = query.separated(", ");
        values.push_bind(input.brand.clone());
        values.push_bind(input.model.clone());
        values.push_bind(input.manufacturer.clone());
        values.push_bind(input.description.clone());
        values.push_bind(input.code.clone());
        values.push_bind(input.currency.clone());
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

/// The filter half, shared by the page and its count so they cannot drift.
fn push_filters(query: &mut QueryBuilder<Postgres>, filter: &ListArgs) {
    query.push(" WHERE TRUE");
    if let Some(value) = &filter.brand_contains {
        push_name_contains(query, "brand", value);
    }
    /*
     * The search box takes any word a product is known by: the model, the brand
     * that sits above it, the manufacturer, or a scanned code. One term over five
     * columns, so a seller who types `anker` finds the Anker models without
     * reaching for a second field.
     */
    if let Some(value) = &filter.name_contains {
        push_name_contains_any(query, &["model", "brand", "manufacturer", "code"], value);
    }
}

pub(super) fn list(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query = select();
    push_filters(&mut query, filter);
    query.push(" ORDER BY brand ASC, model ASC, id ASC");
    push_pagination(&mut query, filter.pagination);
    query
}

pub(super) fn count(filter: &ListArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT COUNT(*) FROM products");
    push_filters(&mut query, filter);
    query
}

pub(super) fn update(id: i64, input: &UpdateArgs) -> QueryBuilder<Postgres> {
    if input.brand.is_none()
        && input.model.is_none()
        && input.manufacturer.is_none()
        && input.description.is_none()
        && !input.set_code
    {
        return find_by_id(id);
    }

    let mut query = QueryBuilder::new("UPDATE products SET ");
    {
        let mut sets = query.separated(", ");
        if let Some(value) = &input.brand {
            sets.push("brand = ").push_bind_unseparated(value.clone());
        }
        if let Some(value) = &input.model {
            sets.push("model = ").push_bind_unseparated(value.clone());
        }
        if let Some(value) = &input.manufacturer {
            sets.push("manufacturer = ")
                .push_bind_unseparated(value.clone());
        }
        if let Some(value) = &input.description {
            sets.push("description = ")
                .push_bind_unseparated(value.clone());
        }
        // `set_*` separates "leave it" from "write NULL": an optional column has
        // two different absences and a bind alone cannot express both.
        if input.set_code {
            sets.push("code = ")
                .push_bind_unseparated(input.code.clone());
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

pub(super) fn set_currency(
    id: i64,
    currency: String,
    updated_by: Option<i64>,
) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE products SET currency = ");
    query
        .push_bind(currency)
        .push(", updated_at = NOW(), updated_by = ")
        .push_bind(updated_by)
        .push(" WHERE id = ")
        .push_bind(id)
        .push(" RETURNING ")
        .push(COLUMNS);
    query
}

pub(super) fn delete(id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM products WHERE id = ");
    query.push_bind(id);
    query
}
