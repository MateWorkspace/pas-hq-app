use sqlx::{Row, postgres::PgRow};

use crate::domain::models::entity::ProductSkuImage;

pub(crate) fn decode(row: &PgRow) -> Result<ProductSkuImage, sqlx::Error> {
    Ok(ProductSkuImage {
        id: row.try_get("id")?,
        sku_id: row.try_get("sku_id")?,
        object_key: row.try_get("object_key")?,
        alt_text: row.try_get("alt_text")?,
        position: row.try_get("position")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
        created_by: row.try_get("created_by")?,
        updated_by: row.try_get("updated_by")?,
    })
}
