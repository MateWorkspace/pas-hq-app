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
    /// The ISO 4217 code every price of this product uses.
    pub currency: String,
    /// Whether any price exists for a SKU of this product, at any site.
    ///
    /// Not a column: the repository derives it from `prices` because currency may
    /// only change while the product is unpriced. Carried here so a caller can make
    /// that decision from the product it already has instead of asking again.
    pub has_prices: bool,
    /// Whether every active SKU has a global price.
    ///
    /// A location override is optional, so only the `location_id IS NULL` row is
    /// required. Not a column: derived by the repository like [`Self::has_prices`].
    pub prices_complete: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
}
