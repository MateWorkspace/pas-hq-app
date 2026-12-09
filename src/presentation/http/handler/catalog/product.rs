use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{get, patch},
};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::{
            catalog::{
                currency::ChangeProductCurrencyRequest,
                product::{CreateProductRequest, ListProductsQuery, UpdateProductRequest},
            },
            path::IdPath,
        },
        response::{
            catalog::{CurrencyChangeResponse, ProductListResponse},
            error::ApiError,
            page::PageResponse,
        },
    },
    middleware::RequestContext,
};

use super::{
    currency_errmap::currency_error,
    product_errmap::{
        create_product_error, delete_product_error, get_product_error, list_products_error,
        update_product_error,
    },
};

pub(crate) fn routes() -> Router<Arc<Dependencies>> {
    Router::new()
        .route("/v1/products", get(list_products).post(create_product))
        .route(
            "/v1/products/{id}",
            get(get_product)
                .patch(update_product)
                .delete(delete_product),
        )
        .route("/v1/products/{id}/currency", patch(change_product_currency))
}

async fn create_product(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateProductRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let product = dependencies
        .manage_product
        .create_product(&context, request.into())
        .await
        .map_err(create_product_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::catalog::product(
            product,
        )),
    ))
}

async fn update_product(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateProductRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let product = dependencies
        .manage_product
        .update_product(&context, request.into_update(path.id))
        .await
        .map_err(update_product_error)?;

    let mut response = crate::presentation::http::dto::response::catalog::product(product);
    // The detail page has its own gallery call; the cover here saves one request on
    // first paint and is the same object the gallery would list first.
    response.cover_url = dependencies
        .manage_product_image
        .product_covers(&context, vec![response.id])
        .await
        .ok()
        .and_then(|mut covers| covers.remove(&response.id));

    Ok(Json(response))
}

async fn change_product_currency(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<ChangeProductCurrencyRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let change = dependencies
        .change_product_currency
        .change_currency(
            &context,
            crate::domain::usecases::catalog::currency::ChangeCurrencyInput {
                product_id: path.id,
                currency: request.currency,
            },
        )
        .await
        .map_err(currency_error)?;

    Ok(Json::<CurrencyChangeResponse>(
        crate::presentation::http::dto::response::catalog::currency_change(change),
    ))
}

async fn delete_product(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_product
        .delete_product(&context, path.id)
        .await
        .map_err(delete_product_error)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn list_products(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListProductsQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(request) = query?;
    let page =
        crate::presentation::http::dto::request::page::page_from(request.limit, request.offset);

    let products = dependencies
        .manage_product
        .list_products(&context, request.into_list())
        .await
        .map_err(list_products_error)?;

    let products_total = products.total;

    // One presign per row that has a cover, resolved in a single usecase call so the
    // mapper stays pure. A presign failure drops that row's cover rather than the
    // page, which is why the map is empty-valued on failure rather than an error.
    let ids: Vec<i64> = products.items.iter().map(|product| product.id).collect();
    let covers = dependencies
        .manage_product_image
        .product_covers(&context, ids)
        .await
        .unwrap_or_default();

    let data = products
        .items
        .into_iter()
        .map(|product| {
            let mut response = crate::presentation::http::dto::response::catalog::product(product);
            response.cover_url = covers.get(&response.id).cloned();
            response
        })
        .collect();

    Ok(Json(ProductListResponse {
        data,
        page: PageResponse::new(page, products_total),
    }))
}

async fn get_product(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let product = dependencies
        .manage_product
        .get_product(&context, path.id)
        .await
        .map_err(get_product_error)?;

    let mut response = crate::presentation::http::dto::response::catalog::product(product);
    // The detail page has its own gallery call; the cover here saves one request on
    // first paint and is the same object the gallery would list first.
    response.cover_url = dependencies
        .manage_product_image
        .product_covers(&context, vec![response.id])
        .await
        .ok()
        .and_then(|mut covers| covers.remove(&response.id));

    Ok(Json(response))
}
