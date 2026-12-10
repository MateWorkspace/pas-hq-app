use std::sync::Arc;

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::{
            catalog::sku::{RegenerateQuery, UpdateSkuRequest},
            path::IdPath,
        },
        response::{
            catalog::{RegenerationPlanResponse, SkuResponse},
            error::{ApiError, ErrorResponse},
        },
    },
    middleware::RequestContext,
};

use super::sku_errmap::{
    delete_sku_error, list_skus_error, regenerate_skus_error, update_sku_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_skus))
        .routes(routes!(regenerate_skus))
        .routes(routes!(update_sku))
        .routes(routes!(delete_sku))
}

#[utoipa::path(
    get,
    path = "/v1/products/{id}/skus",
    tag = "SKUs",
    operation_id = "listSkus",
    summary = "List a product's sellable combinations",
    description = "Requires `sku:list`. Returns a bare array. Each row carries a \
                   presigned thumbnail URL when it has a picture. Error codes: \
                   PERMISSION_DENIED, SKU_LIST_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "Every SKU of the product", body = [SkuResponse]),
        (status = 403, description = "The caller lacks sku:list", body = ErrorResponse),
        (status = 500, description = "The SKUs could not be read", body = ErrorResponse)
    )
)]
async fn list_skus(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let skus = dependencies
        .manage_sku
        .list_skus(&context, path.id)
        .await
        .map_err(list_skus_error)?;

    // One thumbnail per SKU, resolved together so the matrix is legible without a
    // gallery request per row.
    let ids: Vec<i64> = skus.iter().map(|sku| sku.id).collect();
    let thumbnails = dependencies
        .manage_sku_image
        .sku_thumbnails(&context, ids)
        .await
        .unwrap_or_default();

    Ok(Json(
        skus.into_iter()
            .map(|sku| {
                let mut response = crate::presentation::http::dto::response::catalog::sku(sku);
                response.thumbnail_url = thumbnails.get(&response.id).cloned();
                response
            })
            .collect::<Vec<_>>(),
    ))
}

#[utoipa::path(
    post,
    path = "/v1/products/{id}/skus/regenerate",
    tag = "SKUs",
    operation_id = "regenerateSkus",
    summary = "Reconcile a product's SKUs with its variant design",
    description = "Requires `sku:regenerate`. `?dry_run=true` returns the plan \
                   without writing. A real run keeps unchanged selection keys, \
                   inserts missing keys, and deletes keys that disappeared — taking \
                   their prices, stock, and image objects. Error codes: \
                   PERMISSION_DENIED, PRODUCT_NOT_FOUND, SKU_COMBINATION_CONFLICT, \
                   SKU_CODE_CONFLICT, SKU_REGENERATION_FAILED.",
    params(IdPath, RegenerateQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The plan, or what the run did", body = RegenerationPlanResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks sku:regenerate", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 409, description = "A generated key or code conflicts", body = ErrorResponse),
        (status = 500, description = "The reconciliation failed", body = ErrorResponse)
    )
)]
async fn regenerate_skus(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    query: Result<Query<RegenerateQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Query(query) = query?;

    let plan = dependencies
        .regenerate_product_skus
        .regenerate_product_skus(&context, query.into_input(path.id))
        .await
        .map_err(regenerate_skus_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::catalog::regeneration_plan(plan),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/skus/{id}",
    tag = "SKUs",
    operation_id = "updateSku",
    summary = "Update a SKU's code, barcode, or active state",
    description = "Requires `sku:update`. `code` and `barcode` are tri-state: absent \
                   leaves the value alone, null clears it, a string sets it. Error \
                   codes: PERMISSION_DENIED, SKU_NOT_FOUND, SKU_CODE_TAKEN, \
                   SKU_BARCODE_TAKEN, PRODUCT_BARCODE_INVALID, SKU_UPDATE_FAILED.",
    params(IdPath),
    request_body = UpdateSkuRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated SKU", body = SkuResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks sku:update", body = ErrorResponse),
        (status = 404, description = "The SKU does not exist", body = ErrorResponse),
        (status = 409, description = "The code or barcode is already used", body = ErrorResponse),
        (status = 500, description = "The SKU could not be updated", body = ErrorResponse)
    )
)]
async fn update_sku(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateSkuRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let sku = dependencies
        .manage_sku
        .update_sku(&context, request.into_set(path.id))
        .await
        .map_err(update_sku_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::catalog::sku(sku),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/skus/{id}",
    tag = "SKUs",
    operation_id = "deleteSku",
    summary = "Delete one SKU and its catalog rows",
    description = "Requires `sku:delete`. Cascades its prices, stock, and image rows; \
                   image objects are purged after commit. Error codes: \
                   PERMISSION_DENIED, SKU_NOT_FOUND, SKU_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The SKU was deleted"),
        (status = 403, description = "The caller lacks sku:delete", body = ErrorResponse),
        (status = 404, description = "The SKU does not exist", body = ErrorResponse),
        (status = 500, description = "The SKU could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_sku(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_sku
        .delete_sku(&context, path.id)
        .await
        .map_err(delete_sku_error)?;

    Ok(StatusCode::NO_CONTENT)
}
