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
            inventory::stock::{AdjustStockRequest, TransferStockRequest},
            page::PageQuery,
        },
        response::{
            error::{ApiError, ErrorResponse},
            inventory::{
                InventoryListResponse, InventoryResponse, MovementListResponse, MovementResponse,
            },
            page::PageResponse,
        },
    },
    middleware::RequestContext,
};

use super::stock_errmap::{
    adjust_stock_error, list_movements_error, list_stock_error, transfer_stock_error,
};

pub(crate) use crate::presentation::http::dto::request::path::IdPath;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(adjust_stock))
        .routes(routes!(transfer_stock))
        .routes(routes!(list_by_location))
        .routes(routes!(list_by_sku))
        .routes(routes!(list_movements_by_sku))
        .routes(routes!(list_movements_by_location))
}

#[utoipa::path(
    post,
    path = "/v1/stock/adjustments",
    tag = "Stock",
    operation_id = "adjustStock",
    summary = "Adjust one SKU's balance at a location",
    description = "Requires `stock:adjust`. `quantity` is signed: positive adds, \
                   negative removes. `reason` is one of receipt, sale, transfer, \
                   adjustment, write_off, return. Error codes: STOCK_REASON_INVALID, \
                   PERMISSION_DENIED, STOCK_QUANTITY_INVALID, \
                   STOCK_ADJUSTMENT_NOT_ALLOWED, LOCATION_NOT_FOUND, SKU_NOT_FOUND, \
                   STOCK_ADJUST_FAILED.",
    request_body = AdjustStockRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated balance", body = InventoryResponse),
        (status = 400, description = "The quantity or reason is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks stock:adjust", body = ErrorResponse),
        (status = 404, description = "The location or SKU does not exist", body = ErrorResponse),
        (status = 500, description = "The adjustment failed", body = ErrorResponse)
    )
)]
async fn adjust_stock(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<AdjustStockRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let request = request.into_input().map_err(|message| {
        ApiError::bad_request("STOCK_REASON_INVALID", format!("The {message}."))
    })?;

    let inventory = dependencies
        .adjust_stock
        .adjust_stock(&context, request)
        .await
        .map_err(adjust_stock_error)?;

    Ok(Json(InventoryResponse {
        id: inventory.id,
        location_id: inventory.location_id,
        sku_id: inventory.sku_id,
        stock: inventory.stock,
        audit: crate::presentation::http::dto::response::model::AuditResponse::new(
            inventory.created_at,
            inventory.updated_at,
        ),
    }))
}

#[utoipa::path(
    post,
    path = "/v1/stock/transfers",
    tag = "Stock",
    operation_id = "transferStock",
    summary = "Transfer stock between two locations",
    description = "Requires `movement:transfer`. Source and destination must differ, \
                   quantity must be positive, and the source must hold enough. Writes \
                   one movement row with both location snapshots. Error codes: \
                   PERMISSION_DENIED, TRANSFER_NOT_ALLOWED, LOCATION_NOT_FOUND, \
                   SKU_NOT_FOUND, TRANSFER_FAILED.",
    request_body = TransferStockRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The recorded transfer", body = MovementResponse),
        (status = 400, description = "The transfer is not allowed", body = ErrorResponse),
        (status = 403, description = "The caller lacks movement:transfer", body = ErrorResponse),
        (status = 404, description = "The location or SKU does not exist", body = ErrorResponse),
        (status = 500, description = "The transfer failed", body = ErrorResponse)
    )
)]
async fn transfer_stock(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<TransferStockRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let movement = dependencies
        .record_movement
        .transfer_stock(&context, request.into())
        .await
        .map_err(transfer_stock_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::inventory::movement(movement)),
    ))
}

#[utoipa::path(
    get,
    path = "/v1/stock/by-location/{id}",
    tag = "Stock",
    operation_id = "listStockByLocation",
    summary = "List the balances held at one location",
    description = "Requires `stock:list`. Error codes: PERMISSION_DENIED, \
                   STOCK_LIST_FAILED.",
    params(IdPath, PageQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of balances", body = InventoryListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks stock:list", body = ErrorResponse),
        (status = 500, description = "The balances could not be read", body = ErrorResponse)
    )
)]
async fn list_by_location(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Query(page) = query?;
    let page = page.into_page();

    let items = dependencies
        .get_stock
        .list_stock_by_location(
            &context,
            crate::domain::usecases::inventory::stock::StockByLocation {
                location_id: path.id,
                page,
            },
        )
        .await
        .map_err(list_stock_error)?;

    let items_total = items.total;

    Ok(Json(InventoryListResponse {
        data: items
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::inventory::inventory)
            .collect(),
        page: PageResponse::new(page, items_total),
    }))
}

#[utoipa::path(
    get,
    path = "/v1/stock/by-sku/{id}",
    tag = "Stock",
    operation_id = "listStockBySku",
    summary = "List where one SKU is held",
    description = "Requires `stock:list`. Error codes: PERMISSION_DENIED, \
                   STOCK_LIST_FAILED.",
    params(IdPath, PageQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of balances", body = InventoryListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks stock:list", body = ErrorResponse),
        (status = 500, description = "The balances could not be read", body = ErrorResponse)
    )
)]
async fn list_by_sku(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Query(page) = query?;
    let page = page.into_page();

    let items = dependencies
        .get_stock
        .list_stock_by_sku(
            &context,
            crate::domain::usecases::inventory::stock::StockBySku {
                sku_id: path.id,
                page,
            },
        )
        .await
        .map_err(list_stock_error)?;

    let items_total = items.total;

    Ok(Json(InventoryListResponse {
        data: items
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::inventory::inventory)
            .collect(),
        page: PageResponse::new(page, items_total),
    }))
}

#[utoipa::path(
    get,
    path = "/v1/stock/movements/by-sku/{id}",
    tag = "Stock",
    operation_id = "listMovementsBySku",
    summary = "Read the movement ledger for one SKU",
    description = "Requires `movement:list`. Rows keep the SKU and location names \
                   captured at write time, so history survives deletion. Error codes: \
                   PERMISSION_DENIED, MOVEMENT_LIST_FAILED.",
    params(IdPath, PageQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of movements", body = MovementListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks movement:list", body = ErrorResponse),
        (status = 500, description = "The ledger could not be read", body = ErrorResponse)
    )
)]
async fn list_movements_by_sku(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Query(page) = query?;
    let page = page.into_page();

    let items = dependencies
        .list_stock
        .list_stock_movements_by_sku(
            &context,
            crate::domain::usecases::inventory::stock::MovementBySku {
                sku_id: path.id,
                page,
            },
        )
        .await
        .map_err(list_movements_error)?;

    let items_total = items.total;

    Ok(Json(MovementListResponse {
        data: items
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::inventory::movement)
            .collect(),
        page: PageResponse::new(page, items_total),
    }))
}

#[utoipa::path(
    get,
    path = "/v1/stock/movements/by-location/{id}",
    tag = "Stock",
    operation_id = "listMovementsByLocation",
    summary = "Read the movement ledger for one location",
    description = "Requires `movement:list`. Rows keep the SKU and location names \
                   captured at write time, so history survives deletion. Error codes: \
                   PERMISSION_DENIED, MOVEMENT_LIST_FAILED.",
    params(IdPath, PageQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of movements", body = MovementListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks movement:list", body = ErrorResponse),
        (status = 500, description = "The ledger could not be read", body = ErrorResponse)
    )
)]
async fn list_movements_by_location(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Query(page) = query?;
    let page = page.into_page();

    let items = dependencies
        .list_stock
        .list_stock_movements_by_location(
            &context,
            crate::domain::usecases::inventory::stock::MovementByLocation {
                location_id: path.id,
                page,
            },
        )
        .await
        .map_err(list_movements_error)?;

    let items_total = items.total;

    Ok(Json(MovementListResponse {
        data: items
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::inventory::movement)
            .collect(),
        page: PageResponse::new(page, items_total),
    }))
}
