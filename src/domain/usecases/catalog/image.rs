use crate::domain::models::{
    AppContext,
    entity::{ProductImage, ProductSkuImage},
};

use super::super::UsecaseFuture;

/// A picture of a product or a SKU, as a caller sees it.
///
/// `url` is presigned on read and never stored; it is `None` when object storage is
/// not configured, which is a state the page renders as "no picture" rather than an
/// error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageView {
    pub id: i64,
    pub url: Option<String>,
    pub alt_text: String,
    pub position: i32,
}

/// Bytes supplied for an upload.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UploadImage {
    pub content: Vec<u8>,
    /// Reported MIME type; the decoded format decides the extension.
    pub content_type: String,
    pub alt_text: String,
}

/// One owner's gallery.
pub struct ImageGalleryPage {
    pub images: Vec<ImageView>,
}

/// Global pictures of a product.
pub trait ManageProductImage: Send + Sync {
    fn list_product_images<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
    ) -> UsecaseFuture<'a, Vec<ImageView>>;

    fn upload_product_image<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
        input: UploadImage,
    ) -> UsecaseFuture<'a, ImageView>;

    fn update_product_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
        alt_text: Option<String>,
    ) -> UsecaseFuture<'a, ImageView>;

    fn reorder_product_images<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
        ordered_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, Vec<ImageView>>;

    fn remove_product_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
    ) -> UsecaseFuture<'a, ()>;

    /// The cover URL of a set of products, keyed by product id.
    ///
    /// One call for the list page rather than a presign per row at the call site, and
    /// a presign failure degrades to no cover instead of failing the list.
    fn product_covers<'a>(
        &'a self,
        context: &'a AppContext,
        product_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, std::collections::HashMap<i64, String>>;
}

/// Pictures of one SKU.
pub trait ManageSkuImage: Send + Sync {
    fn list_sku_images<'a>(
        &'a self,
        context: &'a AppContext,
        sku_id: i64,
    ) -> UsecaseFuture<'a, Vec<ImageView>>;

    fn upload_sku_image<'a>(
        &'a self,
        context: &'a AppContext,
        sku_id: i64,
        input: UploadImage,
    ) -> UsecaseFuture<'a, ImageView>;

    fn update_sku_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
        alt_text: Option<String>,
    ) -> UsecaseFuture<'a, ImageView>;

    fn reorder_sku_images<'a>(
        &'a self,
        context: &'a AppContext,
        sku_id: i64,
        ordered_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, Vec<ImageView>>;

    fn remove_sku_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
    ) -> UsecaseFuture<'a, ()>;

    /// The thumbnail URL of each SKU, keyed by SKU id, for a product's matrix.
    fn sku_thumbnails<'a>(
        &'a self,
        context: &'a AppContext,
        sku_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, std::collections::HashMap<i64, String>>;
}

/// Convert a stored row and its presigned URL into a view.
pub(crate) fn product_image_view(image: ProductImage, url: Option<String>) -> ImageView {
    ImageView {
        id: image.id,
        url,
        alt_text: image.alt_text,
        position: image.position,
    }
}

pub(crate) fn sku_image_view(image: ProductSkuImage, url: Option<String>) -> ImageView {
    ImageView {
        id: image.id,
        url,
        alt_text: image.alt_text,
        position: image.position,
    }
}
