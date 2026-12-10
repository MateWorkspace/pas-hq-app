use serde::Deserialize;

/// The multipart body accepted by product and SKU image uploads.
///
/// The handler reads the parts directly; this schema exists only for the document.
#[derive(utoipa::ToSchema)]
pub struct ImageUploadRequest {
    /// JPEG or PNG, decoded at most 5 MiB.
    #[schema(value_type = String, format = Binary)]
    pub image: String,
    pub alt_text: Option<String>,
}

use crate::domain::usecases::catalog::image::UploadImage;

/// The JSON half of an image update. Uploads are multipart instead.
#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateImageRequest {
    #[serde(default)]
    pub alt_text: Option<String>,
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReorderImagesRequest {
    /// The gallery's ids in their new order. Must be a full permutation.
    pub image_ids: Vec<i64>,
}

/// Build an upload from the bytes and alt text a multipart request carried.
pub(crate) fn upload_image(
    content: Vec<u8>,
    content_type: String,
    alt_text: String,
) -> UploadImage {
    UploadImage {
        content,
        content_type,
        alt_text,
    }
}
