use std::sync::Arc;

use axum::{
    Json,
    extract::{
        Multipart, Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::{
            catalog::image::{ImageUploadRequest, ReorderImagesRequest, UpdateImageRequest},
            path::IdPath,
        },
        response::{
            catalog::{ImageListResponse, ImageResponse},
            error::{ApiError, ErrorResponse},
        },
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

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_product_images))
        .routes(routes!(upload_product_image))
        .routes(routes!(reorder_product_images))
        .routes(routes!(update_product_image))
        .routes(routes!(remove_product_image))
        .routes(routes!(list_sku_images))
        .routes(routes!(upload_sku_image))
        .routes(routes!(reorder_sku_images))
        .routes(routes!(update_sku_image))
        .routes(routes!(remove_sku_image))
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

#[utoipa::path(
    get,
    path = "/v1/products/{id}/images",
    tag = "Products",
    operation_id = "listProductImages",
    summary = "List a product's gallery",
    description = "Authenticated; the usecase has no read guard. Position 0 is the \
                   cover. Every row carries a presigned URL when storage is configured.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The product's pictures", body = ImageListResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 500, description = "The gallery could not be read", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    post,
    path = "/v1/products/{id}/images",
    tag = "Products",
    operation_id = "uploadProductImage",
    summary = "Add a picture to a product's gallery",
    description = "Requires `product:update`. Multipart with a required `image` part \
                   (JPEG/PNG/WebP, decoded at most 5 MiB) and an optional `alt_text`. \
                   A product holds at most 12 pictures. Error codes include \
                   IMAGE_LIMIT_REACHED, IMAGE_REQUIRED, IMAGE_TOO_LARGE, IMAGE_INVALID.",
    params(IdPath),
    request_body(content = ImageUploadRequest, content_type = "multipart/form-data"),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The stored picture", body = ImageResponse),
        (status = 400, description = "The upload is invalid or storage is unavailable", body = ErrorResponse),
        (status = 403, description = "The caller lacks product:update", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 409, description = "The gallery is at its ceiling", body = ErrorResponse),
        (status = 500, description = "The picture could not be stored", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    put,
    path = "/v1/products/{id}/images/order",
    tag = "Products",
    operation_id = "reorderProductImages",
    summary = "Reorder a product's gallery",
    description = "Requires `product:update`. `image_ids` must be a full permutation \
                   of the gallery; position 0 is the cover. Error codes include \
                   PRODUCT_IMAGE_ORDER_INVALID and PRODUCT_IMAGE_POSITION_CONFLICT.",
    params(IdPath),
    request_body = ReorderImagesRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The reordered gallery", body = ImageListResponse),
        (status = 400, description = "The order is not a full permutation", body = ErrorResponse),
        (status = 403, description = "The caller lacks product:update", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 409, description = "A position is already occupied", body = ErrorResponse),
        (status = 500, description = "The reorder failed", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    patch,
    path = "/v1/product-images/{id}",
    tag = "Products",
    operation_id = "updateProductImage",
    summary = "Update a product picture's alt text",
    description = "Requires `product:update`. `alt_text` is optional. Error codes \
                   include IMAGE_ALT_TEXT_TOO_LONG and PRODUCT_IMAGE_NOT_FOUND.",
    params(IdPath),
    request_body = UpdateImageRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated picture", body = ImageResponse),
        (status = 400, description = "The alt text is too long", body = ErrorResponse),
        (status = 403, description = "The caller lacks product:update", body = ErrorResponse),
        (status = 404, description = "The picture does not exist", body = ErrorResponse),
        (status = 500, description = "The picture could not be updated", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    delete,
    path = "/v1/product-images/{id}",
    tag = "Products",
    operation_id = "removeProductImage",
    summary = "Remove a picture from a product's gallery",
    description = "Requires `product:update`. The row is deleted and the object is \
                   removed after commit. Error codes include PRODUCT_IMAGE_NOT_FOUND.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The picture was removed"),
        (status = 403, description = "The caller lacks product:update", body = ErrorResponse),
        (status = 404, description = "The picture does not exist", body = ErrorResponse),
        (status = 500, description = "The picture could not be removed", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    get,
    path = "/v1/skus/{id}/images",
    tag = "SKUs",
    operation_id = "listSkuImages",
    summary = "List a SKU's gallery",
    description = "Authenticated; the usecase has no read guard. Position 0 is the row \
                   thumbnail. Every row carries a presigned URL when storage is \
                   configured.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The SKU's pictures", body = ImageListResponse),
        (status = 404, description = "The SKU does not exist", body = ErrorResponse),
        (status = 500, description = "The gallery could not be read", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    post,
    path = "/v1/skus/{id}/images",
    tag = "SKUs",
    operation_id = "uploadSkuImage",
    summary = "Add a picture to a SKU's gallery",
    description = "Requires `sku:update`. Multipart with a required `image` part \
                   (JPEG/PNG/WebP, decoded at most 5 MiB) and an optional `alt_text`. \
                   A SKU holds at most 4 pictures. Error codes include \
                   IMAGE_LIMIT_REACHED, IMAGE_REQUIRED, IMAGE_TOO_LARGE, IMAGE_INVALID.",
    params(IdPath),
    request_body(content = ImageUploadRequest, content_type = "multipart/form-data"),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The stored picture", body = ImageResponse),
        (status = 400, description = "The upload is invalid or storage is unavailable", body = ErrorResponse),
        (status = 403, description = "The caller lacks sku:update", body = ErrorResponse),
        (status = 404, description = "The SKU does not exist", body = ErrorResponse),
        (status = 409, description = "The gallery is at its ceiling", body = ErrorResponse),
        (status = 500, description = "The picture could not be stored", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    put,
    path = "/v1/skus/{id}/images/order",
    tag = "SKUs",
    operation_id = "reorderSkuImages",
    summary = "Reorder a SKU's gallery",
    description = "Requires `sku:update`. `image_ids` must be a full permutation of \
                   the gallery; position 0 is the row thumbnail. Error codes include \
                   PRODUCT_IMAGE_ORDER_INVALID and PRODUCT_IMAGE_POSITION_CONFLICT.",
    params(IdPath),
    request_body = ReorderImagesRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The reordered gallery", body = ImageListResponse),
        (status = 400, description = "The order is not a full permutation", body = ErrorResponse),
        (status = 403, description = "The caller lacks sku:update", body = ErrorResponse),
        (status = 404, description = "The SKU does not exist", body = ErrorResponse),
        (status = 409, description = "A position is already occupied", body = ErrorResponse),
        (status = 500, description = "The reorder failed", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    patch,
    path = "/v1/sku-images/{id}",
    tag = "SKUs",
    operation_id = "updateSkuImage",
    summary = "Update a SKU picture's alt text",
    description = "Requires `sku:update`. Error codes include \
                   IMAGE_ALT_TEXT_TOO_LONG and PRODUCT_SKU_IMAGE_NOT_FOUND.",
    params(IdPath),
    request_body = UpdateImageRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated picture", body = ImageResponse),
        (status = 400, description = "The alt text is too long", body = ErrorResponse),
        (status = 403, description = "The caller lacks sku:update", body = ErrorResponse),
        (status = 404, description = "The picture does not exist", body = ErrorResponse),
        (status = 500, description = "The picture could not be updated", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    delete,
    path = "/v1/sku-images/{id}",
    tag = "SKUs",
    operation_id = "removeSkuImage",
    summary = "Remove a picture from a SKU's gallery",
    description = "Requires `sku:update`. The row is deleted and the object is \
                   removed after commit. Error codes include \
                   PRODUCT_SKU_IMAGE_NOT_FOUND.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The picture was removed"),
        (status = 403, description = "The caller lacks sku:update", body = ErrorResponse),
        (status = 404, description = "The picture does not exist", body = ErrorResponse),
        (status = 500, description = "The picture could not be removed", body = ErrorResponse)
    )
)]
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
