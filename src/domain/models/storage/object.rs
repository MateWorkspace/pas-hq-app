//! Object keys.
//!
//! A key is domain vocabulary, not a storage detail: a row stores one, and what makes
//! it safe to replace is the decision to mint a new key per upload rather than
//! overwrite the old one. Keeping the shapes here lets the application generate a key
//! without reaching into the adapter that happens to store it.
//!
//! Keys are relative to the scope's configured prefix, never absolute. The adapter
//! joins the prefix; nothing above it needs to know one exists.

use uuid::Uuid;

/// The object key for one avatar, `{uuid}.{extension}`.
///
/// A fresh uuid per upload is what makes replacement safe: the previous object keeps
/// serving until its URL expires, so a reader never sees a half-written file. It also
/// defeats a browser cache, because the key it already holds is a different key.
pub fn avatar_key(extension: &str) -> String {
    let extension = extension.trim_start_matches('.');
    format!("{}.{extension}", Uuid::new_v4())
}

/// The object key for one product image, `{product_id}/{uuid}.{extension}`.
///
/// Grouped by product so a bucket listing is readable and a future cleanup can walk
/// one product at a time. The id is not a foreign key or an identity: the row owns
/// the picture, and the key only records what the object was for.
pub fn product_image_key(product_id: i64, extension: &str) -> String {
    let extension = extension.trim_start_matches('.');
    format!("{product_id}/{}.{extension}", Uuid::new_v4())
}

/// The object key for one SKU image, `{product_id}/skus/{sku_id}/{uuid}.{extension}`.
///
/// Nested under the product it belongs to, because a SKU is meaningless without one
/// and a manual bucket triage runs product first.
pub fn sku_image_key(product_id: i64, sku_id: i64, extension: &str) -> String {
    let extension = extension.trim_start_matches('.');
    format!("{product_id}/skus/{sku_id}/{}.{extension}", Uuid::new_v4())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_avatar_key_is_one_uuid_and_an_extension() {
        let key = avatar_key(".png");
        assert!(key.ends_with(".png"));
        assert_eq!(key.matches('/').count(), 0);
        assert_eq!(key.len(), 36 + 4);
    }

    #[test]
    fn image_keys_are_grouped_by_owner() {
        assert!(product_image_key(7, "jpg").starts_with("7/"));
        assert!(sku_image_key(7, 42, "jpg").starts_with("7/skus/42/"));
    }

    #[test]
    fn two_uploads_never_share_a_key() {
        assert_ne!(product_image_key(7, "jpg"), product_image_key(7, "jpg"));
    }
}
