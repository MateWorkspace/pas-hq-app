use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    response::IntoResponse,
    routing::get,
};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::catalog::currency::ExchangeRateQuery,
        response::{catalog::ExchangeRateResponse, error::ApiError},
    },
    middleware::RequestContext,
};

use super::currency_errmap::currency_error;

pub(crate) fn routes() -> Router<Arc<Dependencies>> {
    Router::new()
        .route("/v1/currencies", get(list_currencies))
        .route("/v1/currencies/rate", get(exchange_rate))
}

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
