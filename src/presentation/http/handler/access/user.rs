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
            access::user::{
                CreateUserRequest, ListUsersQuery, ResetPasswordRequest, UpdateUserRequest,
            },
            path::IdPath,
        },
        response::{
            access::{UserDetailResponse, UserListResponse, UserResponse},
            error::{ApiError, ErrorResponse},
            page::PageResponse,
        },
    },
    middleware::RequestContext,
};

use super::user_errmap::{
    create_user_error, delete_user_error, get_user_error, list_users_error, reset_password_error,
    update_user_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_users))
        .routes(routes!(create_user))
        .routes(routes!(get_user))
        .routes(routes!(update_user))
        .routes(routes!(delete_user))
        .routes(routes!(reset_password))
}

#[utoipa::path(
    post,
    path = "/v1/users",
    tag = "Users",
    operation_id = "createUser",
    summary = "Create a user and its credentials",
    description = "Requires `user:create`. The username, email, and phone are unique; \
                   email and phone are stored but not verified. Error codes include \
                   USERNAME_TAKEN, EMAIL_TAKEN, PHONE_TAKEN, ROLE_NOT_FOUND, and the \
                   password-policy codes.",
    request_body = CreateUserRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The created user", body = UserResponse),
        (status = 400, description = "A field or password is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks user:create", body = ErrorResponse),
        (status = 404, description = "The role does not exist", body = ErrorResponse),
        (status = 409, description = "A username, email, or phone is already taken", body = ErrorResponse),
        (status = 500, description = "The user could not be created", body = ErrorResponse)
    )
)]
async fn create_user(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateUserRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let user = dependencies
        .manage_user
        .create_user(&context, request.into())
        .await
        .map_err(create_user_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::access::user(user)),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/users/{id}",
    tag = "Users",
    operation_id = "updateUser",
    summary = "Update a user's role, identity, or suspension",
    description = "Requires `user:update`. `suspended_until` is RFC 3339; \
                   `clear_suspended_until` clears it. A bad timestamp answers \
                   SUSPENDED_UNTIL_INVALID.",
    params(IdPath),
    request_body = UpdateUserRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated user", body = UserResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks user:update", body = ErrorResponse),
        (status = 404, description = "The user or role does not exist", body = ErrorResponse),
        (status = 500, description = "The user could not be updated", body = ErrorResponse)
    )
)]
async fn update_user(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateUserRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let request = request.into_update(path.id).map_err(|message| {
        ApiError::bad_request("SUSPENDED_UNTIL_INVALID", format!("The {message}."))
    })?;

    let user = dependencies
        .manage_user
        .update_user(&context, request)
        .await
        .map_err(update_user_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::access::user(user),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/users/{id}",
    tag = "Users",
    operation_id = "deleteUser",
    summary = "Delete a user",
    description = "Requires `user:delete`. A user with credentials or API keys cannot \
                   be deleted implicitly; the database restricts it. Error codes: \
                   PERMISSION_DENIED, USER_NOT_FOUND, USER_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The user was deleted"),
        (status = 403, description = "The caller lacks user:delete", body = ErrorResponse),
        (status = 404, description = "The user does not exist", body = ErrorResponse),
        (status = 500, description = "The user could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_user(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_user
        .delete_user(&context, path.id)
        .await
        .map_err(delete_user_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/v1/users/{id}/password",
    tag = "Users",
    operation_id = "resetUserPassword",
    summary = "Set a user's password as an administrator",
    description = "Requires `user:reset_password`. Applies the password policy. Error \
                   codes include the password-policy codes, PERMISSION_DENIED, \
                   CREDENTIALS_NOT_FOUND, USER_PASSWORD_RESET_FAILED.",
    params(IdPath),
    request_body = ResetPasswordRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The password was changed"),
        (status = 400, description = "The password is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks user:reset_password", body = ErrorResponse),
        (status = 404, description = "The user has no credentials", body = ErrorResponse),
        (status = 500, description = "The password could not be changed", body = ErrorResponse)
    )
)]
async fn reset_password(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<ResetPasswordRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    dependencies
        .manage_user
        .reset_password(&context, path.id, request.new_password)
        .await
        .map_err(reset_password_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/v1/users",
    tag = "Users",
    operation_id = "listUsers",
    summary = "List users",
    description = "Requires `user:list`. Error codes: PERMISSION_DENIED, \
                   USER_LIST_FAILED.",
    params(ListUsersQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of users", body = UserListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks user:list", body = ErrorResponse),
        (status = 500, description = "The users could not be read", body = ErrorResponse)
    )
)]
async fn list_users(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListUsersQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(request) = query?;
    let page =
        crate::presentation::http::dto::request::page::page_from(request.limit, request.offset);

    let users = dependencies
        .manage_user
        .list_users(&context, request.into_list())
        .await
        .map_err(list_users_error)?;

    let users_total = users.total;

    Ok(Json(UserListResponse {
        data: users
            .items
            .iter()
            .map(|user| crate::presentation::http::dto::response::access::user(user.clone()))
            .collect(),
        page: PageResponse::new(page, users_total),
    }))
}

#[utoipa::path(
    get,
    path = "/v1/users/{id}",
    tag = "Users",
    operation_id = "getUser",
    summary = "Read one user and its credentials",
    description = "Requires `user:get`. Error codes: PERMISSION_DENIED, \
                   USER_NOT_FOUND, USER_READ_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The user and optional credentials", body = UserDetailResponse),
        (status = 403, description = "The caller lacks user:get", body = ErrorResponse),
        (status = 404, description = "The user does not exist", body = ErrorResponse),
        (status = 500, description = "The user could not be read", body = ErrorResponse)
    )
)]
async fn get_user(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let user = dependencies
        .manage_user
        .get_user(&context, path.id)
        .await
        .map_err(get_user_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::access::user_detail(user),
    ))
}
