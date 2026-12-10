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
            api_key::{CreateOwnApiKeyRequest, SetActiveRequest},
            page::PageQuery,
            path::IdPath,
        },
        response::{
            api_key::{ApiKeyListResponse, ApiKeyResponse, IssuedApiKeyResponse},
            error::{ApiError, ErrorResponse},
            page::PageResponse,
        },
    },
    middleware::RequestContext,
};

use super::api_key_errmap::{
    own_create_error, own_delete_error, own_list_error, own_rotate_error, own_set_active_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_own_api_keys))
        .routes(routes!(create_own_api_key))
        .routes(routes!(set_own_api_key_active))
        .routes(routes!(delete_own_api_key))
        .routes(routes!(rotate_own_api_key))
}

#[utoipa::path(
    get,
    path = "/v1/profile/api-keys",
    tag = "Profile",
    operation_id = "listOwnApiKeys",
    summary = "List the caller's own API keys",
    description = "Self-service. Error codes: AUTHENTICATION_REQUIRED, \
                   API_KEY_LIST_FAILED.",
    params(PageQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of the caller's keys", body = ApiKeyListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 500, description = "The keys could not be read", body = ErrorResponse)
    )
)]
async fn list_own_api_keys(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(page) = query?;
    let page = page.into_page();

    let keys = dependencies
        .manage_own_api_key
        .list_own_api_keys(&context, page)
        .await
        .map_err(own_list_error)?;

    let keys_total = keys.total;

    Ok(Json(ApiKeyListResponse {
        data: keys
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::api_key::api_key)
            .collect(),
        page: PageResponse::new(page, keys_total),
    }))
}

#[utoipa::path(
    post,
    path = "/v1/profile/api-keys",
    tag = "Profile",
    operation_id = "createOwnApiKey",
    summary = "Create an API key for the caller",
    description = "Self-service. The secret is returned once in `key`; only its hash \
                   and redacted preview are stored. Error codes: \
                   AUTHENTICATION_REQUIRED, API_KEY_NAME_TOO_SHORT, \
                   API_KEY_NAME_TOO_LONG, API_KEY_DESCRIPTION_TOO_LONG, \
                   API_KEY_NAME_TAKEN, API_KEY_CREATE_FAILED.",
    request_body = CreateOwnApiKeyRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The issued key and its stored record", body = IssuedApiKeyResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 409, description = "The caller already has a key with that name", body = ErrorResponse),
        (status = 500, description = "The key could not be created", body = ErrorResponse)
    )
)]
async fn create_own_api_key(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateOwnApiKeyRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let issued = dependencies
        .manage_own_api_key
        .create_own_api_key(&context, request.into())
        .await
        .map_err(own_create_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::api_key::issued(
            issued,
        )),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/profile/api-keys/{id}",
    tag = "Profile",
    operation_id = "setOwnApiKeyActive",
    summary = "Activate or deactivate one of the caller's keys",
    description = "Self-service; the key must belong to the caller. Error codes: \
                   AUTHENTICATION_REQUIRED, API_KEY_NOT_YOURS, API_KEY_NOT_FOUND, \
                   API_KEY_UPDATE_FAILED.",
    params(IdPath),
    request_body = SetActiveRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated key", body = ApiKeyResponse),
        (status = 400, description = "Malformed request body", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 403, description = "The key belongs to someone else", body = ErrorResponse),
        (status = 404, description = "The key does not exist", body = ErrorResponse),
        (status = 500, description = "The key could not be updated", body = ErrorResponse)
    )
)]
async fn set_own_api_key_active(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<SetActiveRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let key = dependencies
        .manage_own_api_key
        .set_own_api_key_active(&context, path.id, request.is_active)
        .await
        .map_err(own_set_active_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::api_key::api_key(key),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/profile/api-keys/{id}",
    tag = "Profile",
    operation_id = "deleteOwnApiKey",
    summary = "Delete one of the caller's keys",
    description = "Self-service; the key must belong to the caller. Error codes: \
                   AUTHENTICATION_REQUIRED, API_KEY_NOT_YOURS, API_KEY_NOT_FOUND, \
                   API_KEY_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The key was deleted"),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 403, description = "The key belongs to someone else", body = ErrorResponse),
        (status = 404, description = "The key does not exist", body = ErrorResponse),
        (status = 500, description = "The key could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_own_api_key(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_own_api_key
        .delete_own_api_key(&context, path.id)
        .await
        .map_err(own_delete_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/v1/profile/api-keys/{id}/rotate",
    tag = "Profile",
    operation_id = "rotateOwnApiKey",
    summary = "Rotate one of the caller's keys",
    description = "Self-service; the key must belong to the caller. The old secret \
                   stops working and the new one is returned once. Error codes: \
                   AUTHENTICATION_REQUIRED, API_KEY_NOT_YOURS, API_KEY_NOT_FOUND, \
                   API_KEY_ROTATE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The replacement key and its stored record", body = IssuedApiKeyResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 403, description = "The key belongs to someone else", body = ErrorResponse),
        (status = 404, description = "The key does not exist", body = ErrorResponse),
        (status = 500, description = "The key could not be rotated", body = ErrorResponse)
    )
)]
async fn rotate_own_api_key(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let issued = dependencies
        .manage_own_api_key
        .rotate_own_api_key(&context, path.id)
        .await
        .map_err(own_rotate_error)?;

    Ok(Json(IssuedApiKeyResponse {
        key: issued.raw,
        api_key: crate::presentation::http::dto::response::api_key::api_key(issued.key),
    }))
}
