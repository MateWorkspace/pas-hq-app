use chrono::{DateTime, Utc};

/// One global picture of a product.
///
/// `object_key` names an object in the bucket, not a URL: a URL is presigned when it
/// is read and never stored. `position` orders the gallery, and position 0 is the
/// cover — there is no separate flag, so choosing a cover and reordering cannot
/// disagree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductImage {
    pub id: i64,
    pub product_id: i64,
    pub object_key: String,
    pub alt_text: String,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
}
