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
            catalog::{
                currency::ChangeProductCurrencyRequest,
                product::{CreateProductRequest, ListProductsQuery, UpdateProductRequest},
            },
            path::IdPath,
        },
        response::{
            catalog::{CurrencyChangeResponse, ProductListResponse, ProductResponse},
            error::{ApiError, ErrorResponse},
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

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_products))
        .routes(routes!(create_product))
        .routes(routes!(get_product))
        .routes(routes!(update_product))
        .routes(routes!(delete_product))
        .routes(routes!(change_product_currency))
}

#[utoipa::path(
    post,
    path = "/v1/products",
    tag = "Products",
    operation_id = "createProduct",
    summary = "Create a product",
    description = "Requires `product:create`. `code` is required and catalog-unique. \
                   A new product starts undescribed and in IDR unless a supported \
                   currency is supplied. Error codes: PERMISSION_DENIED, \
                   PRODUCT_BRAND_REQUIRED, PRODUCT_MODEL_REQUIRED, \
                   PRODUCT_MANUFACTURER_REQUIRED, PRODUCT_DESCRIPTION_TOO_LONG, \
                   PRODUCT_CODE_INVALID, PRODUCT_CODE_REQUIRED, PRODUCT_CURRENCY_INVALID, \
                   PRODUCT_ALREADY_EXISTS, PRODUCT_CODE_CONFLICT, PRODUCT_CREATE_FAILED.",
    request_body = CreateProductRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The created product", body = ProductResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks product:create", body = ErrorResponse),
        (status = 409, description = "The brand/model/manufacturer or code already exists", body = ErrorResponse),
        (status = 500, description = "The product could not be created", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    patch,
    path = "/v1/products/{id}",
    tag = "Products",
    operation_id = "updateProduct",
    summary = "Update a product's identity or description",
    description = "Requires `product:update`. `code` is tri-state: absent leaves it \
                   alone, null clears it (refused), a string sets it. Currency is not \
                   accepted here; use PATCH /v1/products/{id}/currency. Error codes \
                   include PRODUCT_NOT_FOUND and the product field codes.",
    params(IdPath),
    request_body = UpdateProductRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated product with its cover URL", body = ProductResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks product:update", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 409, description = "The update conflicts with another product", body = ErrorResponse),
        (status = 500, description = "The product could not be updated", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    patch,
    path = "/v1/products/{id}/currency",
    tag = "Products",
    operation_id = "changeProductCurrency",
    summary = "Change a product's currency and convert every price",
    description = "Requires `price:set`. Fetches a cached daily reference rate and \
                   rewrites every global and site price in one transaction, rounded to \
                   the target's minor units. A product with no prices skips the rate. \
                   Error codes: PERMISSION_DENIED, PRODUCT_CURRENCY_INVALID, \
                   PRODUCT_NOT_FOUND, EXCHANGE_RATE_UNAVAILABLE, CURRENCY_CHANGE_FAILED.",
    params(IdPath),
    request_body = ChangeProductCurrencyRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated product and the conversion, if any", body = CurrencyChangeResponse),
        (status = 400, description = "The currency is not supported", body = ErrorResponse),
        (status = 403, description = "The caller lacks price:set", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 503, description = "No reference rate is available", body = ErrorResponse),
        (status = 500, description = "The conversion failed", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    delete,
    path = "/v1/products/{id}",
    tag = "Products",
    operation_id = "deleteProduct",
    summary = "Delete a product and its catalog rows",
    description = "Requires `product:delete`. Cascades variants, SKUs, prices, \
                   inventories, and image rows; image objects are purged after commit. \
                   Stock movements survive. Error codes: PERMISSION_DENIED, \
                   PRODUCT_NOT_FOUND, PRODUCT_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The product was deleted"),
        (status = 403, description = "The caller lacks product:delete", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 500, description = "The product could not be deleted", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    get,
    path = "/v1/products",
    tag = "Products",
    operation_id = "listProducts",
    summary = "List products",
    description = "Requires `product:list`. Search matches model, brand, \
                   manufacturer, and code. Each row carries a presigned cover URL \
                   when one exists. Error codes: PERMISSION_DENIED, \
                   PRODUCT_LIST_FAILED.",
    params(ListProductsQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of products", body = ProductListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks product:list", body = ErrorResponse),
        (status = 500, description = "The products could not be read", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    get,
    path = "/v1/products/{id}",
    tag = "Products",
    operation_id = "getProduct",
    summary = "Read one product",
    description = "Requires `product:get`. The response includes a presigned cover \
                   URL when one exists. Error codes: PERMISSION_DENIED, \
                   PRODUCT_NOT_FOUND, PRODUCT_READ_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The product", body = ProductResponse),
        (status = 403, description = "The caller lacks product:get", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 500, description = "The product could not be read", body = ErrorResponse)
    )
)]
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
