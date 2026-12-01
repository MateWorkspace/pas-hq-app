use chrono::{DateTime, Utc};

/// One picture of a concrete SKU — the exact variant selection combination.
///
/// The same key and ordering rules as [`super::ProductImage`]. These rows cascade
/// from `sku_id`, and SKUs are regenerated whenever a product's variant design
/// changes, so the row disappearing is expected while its object must be removed
/// deliberately.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductSkuImage {
    pub id: i64,
    pub sku_id: i64,
    pub object_key: String,
    pub alt_text: String,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
}
