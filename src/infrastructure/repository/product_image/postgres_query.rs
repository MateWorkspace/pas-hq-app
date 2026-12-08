use sqlx::{Postgres, QueryBuilder};

use crate::domain::contracts::repository::product_image::CreateImageArgs;

const COLUMNS: &str = "id, product_id, object_key, alt_text, position, created_at, updated_at, created_by, updated_by";

fn select() -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT ");
    query.push(COLUMNS).push(" FROM product_images");
    query
}

/// Append at the end of the gallery: one past the current highest position.
///
/// `COALESCE(MAX(position) + 1, 0)` inside the INSERT keeps the append atomic, so two
/// concurrent uploads cannot both claim the same slot.
pub(super) fn create(input: &CreateImageArgs) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "INSERT INTO product_images (product_id, object_key, alt_text, position, created_by) \
         SELECT ",
    );
    {
        let mut values = query.separated(", ");
        values.push_bind(input.product_id);
        values.push_bind(input.object_key.clone());
        values.push_bind(input.alt_text.clone());
    }
    query
        .push(", COALESCE((SELECT MAX(position) + 1 FROM product_images WHERE product_id = ")
        .push_bind(input.product_id)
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

pub(super) fn list_by_product(product_id: i64) -> QueryBuilder<Postgres> {
    let mut query = select();
    query
        .push(" WHERE product_id = ")
        .push_bind(product_id)
        .push(" ORDER BY position ASC, id ASC");
    query
}

pub(super) fn find_cover(product_id: i64) -> QueryBuilder<Postgres> {
    let mut query = select();
    query
        .push(" WHERE product_id = ")
        .push_bind(product_id)
        .push(" AND position = 0 LIMIT 1");
    query
}

pub(super) fn list_object_keys(product_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT object_key FROM product_images WHERE product_id = ");
    query.push_bind(product_id);
    query
}

pub(super) fn update_alt_text(
    id: i64,
    alt_text: String,
    updated_by: Option<i64>,
) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE product_images SET alt_text = ");
    query.push_bind(alt_text);
    query.push(", updated_at = NOW(), updated_by = ");
    query.push_bind(updated_by);
    query.push(" WHERE id = ").push_bind(id);
    query.push(" RETURNING ").push(COLUMNS);
    query
}

/// Renumber every position of a product from a complete ordering.
///
/// The unique index on `(product_id, position)` is deferred, so a single UPDATE that
/// writes all the new values is valid even while it passes through positions another
/// row still holds. The CASE arms carry the order; rows not named keep their value,
/// which the caller prevents by sending a full permutation.
pub(super) fn reorder(
    product_id: i64,
    ordered_ids: &[i64],
    updated_by: Option<i64>,
) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE product_images SET position = CASE id");
    for (position, id) in ordered_ids.iter().enumerate() {
        query
            .push(" WHEN ")
            .push_bind(*id)
            .push(" THEN ")
            .push_bind(position as i32);
    }
    query.push(" END, updated_at = NOW(), updated_by = ");
    query.push_bind(updated_by);
    query.push(" WHERE product_id = ");
    query.push_bind(product_id);
    query.push(" RETURNING ").push(COLUMNS);
    query
}

/// Delete a row and return the key it named, so its object can be removed.
pub(super) fn delete(id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("DELETE FROM product_images WHERE id = ");
    query.push_bind(id);
    query.push(" RETURNING object_key");
    query
}

/// The ids of a product's gallery, for order validation.
pub(super) fn list_ids(product_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT id FROM product_images WHERE product_id = ");
    query.push_bind(product_id);
    query
}

/// How many pictures a product has.
pub(super) fn count_by_product(product_id: i64) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("SELECT COUNT(*) FROM product_images WHERE product_id = ");
    query.push_bind(product_id);
    query
}
