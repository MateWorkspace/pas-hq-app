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
            api_key::{CreateApiKeyRequest, ListApiKeysQuery, SetActiveRequest},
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
    create_error, delete_error, list_error, list_user_error, rotate_error, set_active_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_api_keys))
        .routes(routes!(create_api_key))
        .routes(routes!(list_user_api_keys))
        .routes(routes!(set_api_key_active))
        .routes(routes!(delete_api_key))
        .routes(routes!(rotate_api_key))
}

#[utoipa::path(
    get,
    path = "/v1/api-keys",
    tag = "API keys",
    operation_id = "listApiKeys",
    summary = "List every user's API keys",
    description = "Requires `apikey:list`. `name_contains` matches the key name and \
                   the owner's display name. Every row carries `user_name`. Error \
                   codes: PERMISSION_DENIED, API_KEY_LIST_FAILED.",
    params(ListApiKeysQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of API keys", body = ApiKeyListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks apikey:list", body = ErrorResponse),
        (status = 500, description = "The keys could not be read", body = ErrorResponse)
    )
)]
async fn list_api_keys(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListApiKeysQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(query) = query?;
    let request = query.into_list();
    let page = request.page;

    let keys = dependencies
        .manage_api_key
        .list_api_keys(&context, request)
        .await
        .map_err(list_error)?;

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
    path = "/v1/api-keys",
    tag = "API keys",
    operation_id = "createApiKey",
    summary = "Create an API key for a user",
    description = "Requires `apikey:create`. The secret is returned once in `key`; \
                   only its hash and redacted preview are stored. Error codes: \
                   PERMISSION_DENIED, API_KEY_NAME_TOO_SHORT, API_KEY_NAME_TOO_LONG, \
                   API_KEY_DESCRIPTION_TOO_LONG, API_KEY_NAME_TAKEN, USER_NOT_FOUND, \
                   API_KEY_CREATE_FAILED.",
    request_body = CreateApiKeyRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The issued key and its stored record", body = IssuedApiKeyResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks apikey:create", body = ErrorResponse),
        (status = 404, description = "The user does not exist", body = ErrorResponse),
        (status = 409, description = "The user already has a key with that name", body = ErrorResponse),
        (status = 500, description = "The key could not be created", body = ErrorResponse)
    )
)]
async fn create_api_key(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateApiKeyRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let issued = dependencies
        .manage_api_key
        .create_api_key(&context, request.into())
        .await
        .map_err(create_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::api_key::issued(
            issued,
        )),
    ))
}

#[utoipa::path(
    get,
    path = "/v1/users/{id}/api-keys",
    tag = "API keys",
    operation_id = "listUserApiKeys",
    summary = "List one user's API keys",
    description = "Requires `apikey:list`. This list has no name search. Error codes: \
                   PERMISSION_DENIED, API_KEY_LIST_FAILED.",
    params(IdPath, PageQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of the user's API keys", body = ApiKeyListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks apikey:list", body = ErrorResponse),
        (status = 500, description = "The keys could not be read", body = ErrorResponse)
    )
)]
async fn list_user_api_keys(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Query(page) = query?;
    let page = page.into_page();

    let keys = dependencies
        .manage_api_key
        .list_user_api_keys(
            &context,
            crate::domain::usecases::access::api_key::ListUserApiKeys {
                user_id: path.id,
                page,
            },
        )
        .await
        .map_err(list_user_error)?;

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
    patch,
    path = "/v1/api-keys/{id}",
    tag = "API keys",
    operation_id = "setApiKeyActive",
    summary = "Activate or deactivate any API key",
    description = "Requires `apikey:update`. A disabled key stops authenticating on \
                   the next request. Error codes: PERMISSION_DENIED, \
                   API_KEY_NOT_FOUND, API_KEY_UPDATE_FAILED.",
    params(IdPath),
    request_body = SetActiveRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated key", body = ApiKeyResponse),
        (status = 400, description = "Malformed request body", body = ErrorResponse),
        (status = 403, description = "The caller lacks apikey:update", body = ErrorResponse),
        (status = 404, description = "The key does not exist", body = ErrorResponse),
        (status = 500, description = "The key could not be updated", body = ErrorResponse)
    )
)]
async fn set_api_key_active(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<SetActiveRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let key = dependencies
        .manage_api_key
        .set_api_key_active(
            &context,
            crate::domain::usecases::access::api_key::SetApiKeyActive {
                id: path.id,
                is_active: request.is_active,
            },
        )
        .await
        .map_err(set_active_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::api_key::api_key(key),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/api-keys/{id}",
    tag = "API keys",
    operation_id = "deleteApiKey",
    summary = "Delete any API key",
    description = "Requires `apikey:delete`. The digest is removed from the cache, so \
                   the key stops working immediately. Error codes: PERMISSION_DENIED, \
                   API_KEY_NOT_FOUND, API_KEY_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The key was deleted"),
        (status = 403, description = "The caller lacks apikey:delete", body = ErrorResponse),
        (status = 404, description = "The key does not exist", body = ErrorResponse),
        (status = 500, description = "The key could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_api_key(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_api_key
        .delete_api_key(&context, path.id)
        .await
        .map_err(delete_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/v1/api-keys/{id}/rotate",
    tag = "API keys",
    operation_id = "rotateApiKey",
    summary = "Rotate any API key",
    description = "Requires `apikey:rotate`. The old secret stops working and the new \
                   one is returned once. Error codes: PERMISSION_DENIED, \
                   API_KEY_NOT_FOUND, API_KEY_ROTATE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The replacement key and its stored record", body = IssuedApiKeyResponse),
        (status = 403, description = "The caller lacks apikey:rotate", body = ErrorResponse),
        (status = 404, description = "The key does not exist", body = ErrorResponse),
        (status = 500, description = "The key could not be rotated", body = ErrorResponse)
    )
)]
async fn rotate_api_key(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let issued = dependencies
        .manage_api_key
        .rotate_api_key(&context, path.id)
        .await
        .map_err(rotate_error)?;

    Ok(Json(IssuedApiKeyResponse {
        key: issued.raw,
        api_key: crate::presentation::http::dto::response::api_key::api_key(issued.key),
    }))
}
