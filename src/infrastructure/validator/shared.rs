use crate::domain::{
    contracts::utility::Logger,
    models::{AppContext, ValidatorError, logger::Meta},
};

pub(crate) const USERNAME_PATTERN: &str = r"\A[A-Za-z0-9._-]+\z";
/// A role slug: lowercase words joined by single hyphens, starting with a letter.
pub(crate) const SLUG_PATTERN: &str = r"\A[a-z][a-z0-9]*(?:-[a-z0-9]+)*\z";
/// A permission slug: `resource:action`, each half a lowercase word.
///
/// Permissions address an operation rather than name an entity, so they are
/// namespaced by the resource they act on. The role pattern would reject every
/// slug the seed catalog and the application's own constants use.
pub(crate) const PERMISSION_SLUG_PATTERN: &str = r"\A[a-z][a-z0-9_]*:[a-z][a-z0-9_]*\z";

pub(crate) const USERNAME_MIN_BYTES: usize = 3;
pub(crate) const USERNAME_MAX_BYTES: usize = 32;
pub(crate) const PASSWORD_MIN_BYTES: usize = 8;
pub(crate) const PASSWORD_MAX_BYTES: usize = 72;
pub(crate) const NAME_MIN_CHARS: usize = 3;
pub(crate) const NAME_MAX_CHARS: usize = 100;
pub(crate) const SLUG_MIN_CHARS: usize = 2;
pub(crate) const SLUG_MAX_CHARS: usize = 64;
pub(crate) const DESCRIPTION_MAX_CHARS: usize = 500;
/// A postal address is a label and a delivery line, not prose.
pub(crate) const ADDRESS_MAX_CHARS: usize = 300;

/// A product description is long-form markdown, so it gets its own ceiling.
///
/// The 500 above is for one-line notes on a role, a location, or a selection. A
/// product's page is where a seller explains the thing — headings, lists, a table
/// of specifications — and 500 characters ends before the first paragraph does.
pub(crate) const PRODUCT_DESCRIPTION_MAX_CHARS: usize = 10_000;
pub(crate) const BIO_MAX_CHARS: usize = 1_000;
/// An internal item code: what a label prints, so no spaces and printable ASCII.
pub(crate) const CODE_PATTERN: &str = r"\A[A-Za-z0-9._/+-]{1,64}\z";
pub(crate) const CODE_MAX_CHARS: usize = 64;
/// A printed barcode: EAN-8 through GTIN-14 are all digits.
pub(crate) const BARCODE_PATTERN: &str = r"\A[0-9]{8,14}\z";
/// A currency code: three uppercase letters, the shape ISO 4217 uses.
pub(crate) const CURRENCY_PATTERN: &str = r"\A[A-Z]{3}\z";
pub(crate) const ALT_TEXT_MAX_CHARS: usize = 200;

pub(crate) fn has_uppercase(value: &str) -> bool {
    value
        .chars()
        .any(|character| character.is_ascii_uppercase())
}

pub(crate) fn has_lowercase(value: &str) -> bool {
    value
        .chars()
        .any(|character| character.is_ascii_lowercase())
}

pub(crate) fn has_digit(value: &str) -> bool {
    value.chars().any(|character| character.is_ascii_digit())
}

pub(crate) fn has_symbol(value: &str) -> bool {
    value.chars().any(|character| {
        !character.is_alphanumeric() && !character.is_whitespace() && !character.is_control()
    })
}

pub(crate) fn reject(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: ValidatorError,
) -> Result<(), ValidatorError> {
    let message = error.to_string();
    let meta = Meta::from([
        ("error_code".into(), error.code().into()),
        ("reason".into(), message.clone().into()),
    ]);
    logger.error(context, tag, &message, Some(&meta));
    Err(error)
}
