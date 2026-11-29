//! Avatar object keys.
//!
//! A key is domain vocabulary, not a storage detail: the account row stores one,
//! and what makes it safe to replace is the decision to mint a new key per upload
//! rather than overwrite the old one. Keeping it here lets application generate a
//! key without reaching into the adapter that happens to store it.

use uuid::Uuid;

/// The object key for one avatar, `{uuid}.{extension}`.
///
/// A fresh uuid per upload is what makes replacement safe: the previous object
/// keeps serving until its URL expires, so a reader never sees a half-written file.
/// It also defeats a browser cache, because the key it already holds is a different
/// key.
pub fn generate_key(extension: &str) -> String {
    format!("{}.{}", Uuid::new_v4(), extension.trim_start_matches('.'))
}
