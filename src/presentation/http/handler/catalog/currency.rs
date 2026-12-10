use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::catalog::currency::ExchangeRateQuery,
        response::{
            catalog::{CurrencyResponse, ExchangeRateResponse},
            error::{ApiError, ErrorResponse},
        },
    },
    middleware::RequestContext,
};

use super::currency_errmap::currency_error;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_currencies))
        .routes(routes!(exchange_rate))
}

#[utoipa::path(
    get,
    path = "/v1/currencies",
    tag = "Currencies",
    operation_id = "listCurrencies",
    summary = "List the supported currencies",
    description = "Authenticated but needs no permission. Returns a bare array. Error \
                   codes: PERMISSION_DENIED (unreachable), CURRENCY_CHANGE_FAILED.",
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "Every supported currency", body = [CurrencyResponse]),
        (status = 500, description = "The catalog could not be read", body = ErrorResponse)
    )
)]
async fn list_currencies(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<impl IntoResponse, ApiError> {
    let currencies = dependencies
        .manage_currency
        .list(&context)
        .await
        .map_err(currency_error)?;

    Ok(Json(
        currencies
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::currency)
            .collect::<Vec<_>>(),
    ))
}

#[utoipa::path(
    get,
    path = "/v1/currencies/rate",
    tag = "Currencies",
    operation_id = "getExchangeRate",
    summary = "Read a cached daily reference rate",
    description = "Authenticated but needs no permission. The rate is approximate and \
                   not a settlement rate. Error codes: PRODUCT_CURRENCY_INVALID, \
                   EXCHANGE_RATE_UNAVAILABLE, CURRENCY_CHANGE_FAILED.",
    params(ExchangeRateQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The reference rate", body = ExchangeRateResponse),
        (status = 400, description = "A currency code is not supported", body = ErrorResponse),
        (status = 503, description = "No reference rate is available", body = ErrorResponse),
        (status = 500, description = "The rate could not be read", body = ErrorResponse)
    )
)]
async fn exchange_rate(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ExchangeRateQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(query) = query?;

    let rate = dependencies
        .manage_currency
        .rate(
            &context,
            crate::domain::usecases::catalog::currency::ExchangeRateRequest {
                from: query.from,
                to: query.to,
            },
        )
        .await
        .map_err(currency_error)?;

    Ok(Json::<ExchangeRateResponse>(
        crate::presentation::http::dto::response::catalog::exchange_rate(rate),
    ))
}
