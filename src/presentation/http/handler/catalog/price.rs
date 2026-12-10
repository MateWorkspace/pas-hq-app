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
            catalog::price::{EffectivePriceQuery, RemovePriceQuery, SetPriceRequest},
            path::IdPath,
        },
        response::{
            catalog::PriceResponse,
            error::{ApiError, ErrorResponse},
        },
    },
    middleware::RequestContext,
};

use super::price_errmap::{
    effective_price_error, list_prices_error, remove_price_error, set_price_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_prices))
        .routes(routes!(set_price))
        .routes(routes!(remove_price))
        .routes(routes!(effective_price))
}

#[utoipa::path(
    get,
    path = "/v1/skus/{id}/prices",
    tag = "Prices",
    operation_id = "listPrices",
    summary = "List every price row of a SKU",
    description = "Requires `price:list`. Returns a bare array. A row with a null \
                   `location_id` is the global price; a set one is a site override. \
                   Error codes: PERMISSION_DENIED, PRICE_LIST_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "Every price of the SKU", body = [PriceResponse]),
        (status = 403, description = "The caller lacks price:list", body = ErrorResponse),
        (status = 500, description = "The prices could not be read", body = ErrorResponse)
    )
)]
async fn list_prices(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let prices = dependencies
        .manage_price
        .list_prices(&context, path.id)
        .await
        .map_err(list_prices_error)?;

    Ok(Json(
        prices
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::price)
            .collect::<Vec<_>>(),
    ))
}

#[utoipa::path(
    post,
    path = "/v1/prices",
    tag = "Prices",
    operation_id = "setPrice",
    summary = "Create or replace a SKU's amount at one scope",
    description = "Requires `price:set`. `location_id` absent or null writes the \
                   global price; a set id writes a site override. `amount` is exact \
                   decimal text. Error codes: PRICE_AMOUNT_INVALID, \
                   PERMISSION_DENIED, SKU_NOT_FOUND, LOCATION_NOT_FOUND, \
                   PRICE_CONFLICT, PRICE_SET_FAILED.",
    request_body = SetPriceRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The stored price", body = PriceResponse),
        (status = 400, description = "The amount is not a decimal", body = ErrorResponse),
        (status = 403, description = "The caller lacks price:set", body = ErrorResponse),
        (status = 404, description = "The SKU or location does not exist", body = ErrorResponse),
        (status = 409, description = "The price already exists but could not be replaced", body = ErrorResponse),
        (status = 500, description = "The price could not be stored", body = ErrorResponse)
    )
)]
async fn set_price(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<SetPriceRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let request = request.into_set().map_err(|message| {
        ApiError::bad_request("PRICE_AMOUNT_INVALID", format!("The {message}."))
    })?;

    let price = dependencies
        .manage_price
        .set_price(&context, request)
        .await
        .map_err(set_price_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::catalog::price(
            price,
        )),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/prices",
    tag = "Prices",
    operation_id = "removePrice",
    summary = "Remove a SKU's amount at one scope",
    description = "Requires `price:remove`. `location_id` absent or null removes the \
                   global row; a set id removes the override. Error codes: \
                   PERMISSION_DENIED, PRICE_NOT_FOUND, PRICE_REMOVE_FAILED.",
    params(RemovePriceQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The price was removed"),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks price:remove", body = ErrorResponse),
        (status = 404, description = "There is no price at that scope", body = ErrorResponse),
        (status = 500, description = "The price could not be removed", body = ErrorResponse)
    )
)]
async fn remove_price(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<RemovePriceQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(query) = query?;

    dependencies
        .manage_price
        .remove_price(&context, query.into_key())
        .await
        .map_err(remove_price_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/v1/prices/effective",
    tag = "Prices",
    operation_id = "getEffectivePrice",
    summary = "Resolve the price a SKU actually uses at a location",
    description = "Requires `price:list`. Prefers the site override, then the global \
                   row. Answers 404 PRICE_NOT_SET when neither exists. Error codes: \
                   PERMISSION_DENIED, PRICE_READ_FAILED, PRICE_NOT_SET.",
    params(EffectivePriceQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The effective price", body = PriceResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks price:list", body = ErrorResponse),
        (status = 404, description = "Neither the override nor the global price exists", body = ErrorResponse),
        (status = 500, description = "The price could not be read", body = ErrorResponse)
    )
)]
async fn effective_price(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<EffectivePriceQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(query) = query?;

    let price = dependencies
        .manage_price
        .get_effective_price(&context, query.into_request())
        .await
        .map_err(effective_price_error)?;

    match price {
        Some(price) => Ok(
            Json(crate::presentation::http::dto::response::catalog::price(
                price,
            ))
            .into_response(),
        ),
        None => Err(ApiError::not_found(
            "PRICE_NOT_SET",
            "No price is set for this SKU at this location or globally.",
        )),
    }
}
