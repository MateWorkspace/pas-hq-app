use crate::domain::models::{AppContext, ValidatorError};

/// Field checks for product models.
///
/// Brand, model, and manufacturer are non-blank labels; the description may be
/// empty. `code` and `barcode` are optional, so an empty value is validated as
/// absent by the caller rather than rejected here. Implementations do not normalize
/// or retain input.
pub trait ProductValidator: Send + Sync {
    fn brand(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;

    fn model(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;

    fn manufacturer(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;

    fn description(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;

    /// The internal item code: printable, no spaces, bounded length.
    fn code(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;

    /// The ISO 4217 code every price of this product uses.
    fn currency(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;

    /// The printed barcode: digits only, 8 to 14 of them (EAN-8 through GTIN-14).
    fn barcode(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;

    /// Alt text may be empty; past the limit it stops being a label.
    fn alt_text(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
}
