use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::product_sku_image::CreateImageArgs;

const COLUMNS: &str =
    "id, sku_id, object_key, alt_text, position, created_at, updated_at, created_by, updated_by";

fn select() -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query.push(COLUMNS).push(" FROM product_sku_images");
    query
}

pub(super) fn create(input: &CreateImageArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "INSERT INTO product_sku_images (sku_id, object_key, alt_text, position, created_by) \
         SELECT ",
    );
    {
        let mut values = query.separated(", ");
        values.push_bind(input.sku_id);
        values.push_bind(input.object_key.clone());
        values.push_bind(input.alt_text.clone());
    }
    query
        .push(", COALESCE((SELECT MAX(position) + 1 FROM product_sku_images WHERE sku_id = ")
        .push_bind(input.sku_id)
        .push("), 0)");
    query.push(", ").push_bind(input.created_by);
    query.push(" RETURNING ").push(COLUMNS);
    query
}

pub(super) fn find_by_id(id: i64) -> QueryBuilder<Postgres> {
    let mut query = select();
    query.push(" WHERE id = ").push_bind(id).push(" LIMIT 1");
    query
}

pub(super) fn list_by_sku(sku_id: i64) -> QueryBuilder<Postgres> {
    let mut query = select();
    query
        .push(" WHERE sku_id = ")
        .push_bind(sku_id)
        .push(" ORDER BY position ASC, id ASC");
    query
}

pub(super) fn find_thumbnail(sku_id: i64) -> QueryBuilder<Postgres> {
    let mut query = select();
    query
        .push(" WHERE sku_id = ")
        .push_bind(sku_id)
        .push(" AND position = 0 LIMIT 1");
    query
}

pub(super) fn list_object_keys(sku_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT object_key FROM product_sku_images WHERE sku_id = ");
    query.push_bind(sku_id);
    query
}

/// Every key of one product's SKUs, joined through to the product.
///
/// Used before a product delete and before a regeneration, both of which remove SKUs
/// by cascade and would otherwise leave their objects unnamed in the bucket.
pub(super) fn list_keys_for_product(product_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "SELECT i.sku_id, i.object_key FROM product_sku_images i \
         JOIN product_skus s ON s.id = i.sku_id WHERE s.product_id = ",
    );
    query.push_bind(product_id);
    query
}

pub(super) fn list_keys_of_skus(sku_ids: &[i64]) -> QueryBuilder<Postgres> {
    let mut query =
        QueryBuilder::new("SELECT object_key FROM product_sku_images WHERE sku_id = ANY(");
    query.push_bind(sku_ids.to_vec());
    query.push(")");
    query
}

pub(super) fn update_alt_text(
    id: i64,
    alt_text: String,
    updated_by: Option<i64>,
) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE product_sku_images SET alt_text = ");
    query.push_bind(alt_text);
    query.push(", updated_at = NOW(), updated_by = ");
    query.push_bind(updated_by);
    query.push(" WHERE id = ").push_bind(id);
    query.push(" RETURNING ").push(COLUMNS);
    query
}

pub(super) fn reorder(
    sku_id: i64,
    ordered_ids: &[i64],
    updated_by: Option<i64>,
) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE product_sku_images SET position = CASE id");
    for (position, id) in ordered_ids.iter().enumerate() {
        query
            .push(" WHEN ")
            .push_bind(*id)
            .push(" THEN ")
            .push_bind(position as i32);
    }
    query.push(" END, updated_at = NOW(), updated_by = ");
    query.push_bind(updated_by);
    query.push(" WHERE sku_id = ");
    query.push_bind(sku_id);
    query.push(" RETURNING ").push(COLUMNS);
    query
}

pub(super) fn delete(id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM product_sku_images WHERE id = ");
    query.push_bind(id);
    query.push(" RETURNING object_key");
    query
}

pub(super) fn list_ids(sku_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT id FROM product_sku_images WHERE sku_id = ");
    query.push_bind(sku_id);
    query
}

/// How many pictures a SKU has.
pub(super) fn count_by_sku(sku_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT COUNT(*) FROM product_sku_images WHERE sku_id = ");
    query.push_bind(sku_id);
    query
}
