use chrono::{DateTime, Utc};

/// A product model identified by brand, model, and manufacturer.
///
/// `code` and `barcode` are the operational identifiers: what a label prints, what a
/// counter scans, what an import matches. Both are optional and unique across the
/// catalog when set. Neither is a join key — a SKU-specific barcode is
/// `ProductSku::code`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Product {
    pub id: i64,
    pub brand: String,
    pub model: String,
    pub manufacturer: String,
    pub description: String,
    pub code: Option<String>,
    pub barcode: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
}
