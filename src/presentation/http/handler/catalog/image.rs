use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{
        Multipart, Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, put},
};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::{
            catalog::image::{ReorderImagesRequest, UpdateImageRequest},
            path::IdPath,
        },
        response::{catalog::ImageListResponse, error::ApiError},
    },
    middleware::RequestContext,
};

use super::image_errmap::{
    list_images_error, remove_image_error, reorder_images_error, update_image_error,
    upload_image_error,
};

/// Ceiling on the whole multipart body of one image upload.
///
/// A little above the decoded limit so headers and the boundary do not consume the
/// allowance. The router also installs a body limit; this one bounds the part after
/// the multipart parser has framed it.
const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

pub(crate) fn routes() -> Router<Arc<Dependencies>> {
    Router::new()
        // Product galleries.
        .route(
            "/v1/products/{id}/images",
            get(list_product_images).post(upload_product_image),
        )
        .route(
            "/v1/products/{id}/images/order",
            put(reorder_product_images),
        )
        .route(
            "/v1/product-images/{id}",
            patch(update_product_image).delete(remove_product_image),
        )
        // SKU galleries.
        .route(
            "/v1/skus/{id}/images",
            get(list_sku_images).post(upload_sku_image),
        )
        .route("/v1/skus/{id}/images/order", put(reorder_sku_images))
        .route(
            "/v1/sku-images/{id}",
            delete(remove_sku_image).patch(update_sku_image),
        )
}

/// The bytes and alt text of one multipart image upload.
struct ParsedUpload {
    content: Vec<u8>,
    content_type: String,
    alt_text: String,
}

/// Read an `image` part, plus an optional `alt_text` part.
///
/// Unknown parts are ignored rather than rejected: a browser may append its own
/// fields, and failing on them would be brittle. The image part is required.
async fn parse_upload(mut multipart: Multipart) -> Result<ParsedUpload, ApiError> {
    let mut content: Option<Vec<u8>> = None;
    let mut content_type = String::new();
    let mut alt_text = String::new();

    while let Some(field) = multipart.next_field().await.map_err(|_| {
        ApiError::bad_request("IMAGE_INVALID", "The upload could not be read as a form.")
    })? {
        match field.name() {
            Some("image") => {
                content_type = field.content_type().unwrap_or_default().to_owned();
                let bytes = field.bytes().await.map_err(|_| {
                    ApiError::bad_request("IMAGE_INVALID", "The image could not be read.")
                })?;
                if bytes.len() > MAX_UPLOAD_BYTES {
                    return Err(ApiError::bad_request(
                        "IMAGE_TOO_LARGE",
                        "The image is larger than the allowed size.",
                    ));
                }
                content = Some(bytes.to_vec());
            }
            Some("alt_text") => {
                alt_text = field.text().await.unwrap_or_default();
            }
            _ => continue,
        }
    }

    let content = content
        .ok_or_else(|| ApiError::bad_request("IMAGE_REQUIRED", "Choose an image to upload."))?;

    Ok(ParsedUpload {
        content,
        content_type,
        alt_text,
    })
}

async fn list_product_images(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let images = dependencies
        .manage_product_image
        .list_product_images(&context, path.id)
        .await
        .map_err(list_images_error)?;

    Ok(Json(ImageListResponse {
        data: images
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::image)
            .collect(),
    }))
}

async fn upload_product_image(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let upload = parse_upload(multipart).await?;

    let image = dependencies
        .manage_product_image
        .upload_product_image(
            &context,
            path.id,
            crate::presentation::http::dto::request::catalog::image::upload_image(
                upload.content,
                upload.content_type,
                upload.alt_text,
            ),
        )
        .await
        .map_err(upload_image_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::catalog::image(
            image,
        )),
    ))
}

async fn update_product_image(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateImageRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let image = dependencies
        .manage_product_image
        .update_product_image(&context, path.id, request.alt_text)
        .await
        .map_err(update_image_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::catalog::image(image),
    ))
}

async fn reorder_product_images(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<ReorderImagesRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let images = dependencies
        .manage_product_image
        .reorder_product_images(&context, path.id, request.image_ids)
        .await
        .map_err(reorder_images_error)?;

    Ok(Json(ImageListResponse {
        data: images
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::image)
            .collect(),
    }))
}

async fn remove_product_image(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    dependencies
        .manage_product_image
        .remove_product_image(&context, path.id)
        .await
        .map_err(remove_image_error)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn list_sku_images(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let images = dependencies
        .manage_sku_image
        .list_sku_images(&context, path.id)
        .await
        .map_err(list_images_error)?;

    Ok(Json(ImageListResponse {
        data: images
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::image)
            .collect(),
    }))
}

async fn upload_sku_image(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let upload = parse_upload(multipart).await?;

    let image = dependencies
        .manage_sku_image
        .upload_sku_image(
            &context,
            path.id,
            crate::presentation::http::dto::request::catalog::image::upload_image(
                upload.content,
                upload.content_type,
                upload.alt_text,
            ),
        )
        .await
        .map_err(upload_image_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::catalog::image(
            image,
        )),
    ))
}

async fn update_sku_image(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateImageRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let image = dependencies
        .manage_sku_image
        .update_sku_image(&context, path.id, request.alt_text)
        .await
        .map_err(update_image_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::catalog::image(image),
    ))
}

async fn reorder_sku_images(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<ReorderImagesRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let images = dependencies
        .manage_sku_image
        .reorder_sku_images(&context, path.id, request.image_ids)
        .await
        .map_err(reorder_images_error)?;

    Ok(Json(ImageListResponse {
        data: images
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::image)
            .collect(),
    }))
}

async fn remove_sku_image(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    dependencies
        .manage_sku_image
        .remove_sku_image(&context, path.id)
        .await
        .map_err(remove_image_error)?;

    Ok(StatusCode::NO_CONTENT)
}
