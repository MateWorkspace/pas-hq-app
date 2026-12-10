use std::sync::Arc;

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::profile::{ChangePasswordRequest, UpdateAccountRequest},
        response::{
            error::{ApiError, ErrorResponse},
            profile::AccountResponse,
        },
    },
    middleware::RequestContext,
};

use super::profile_errmap::{change_password_error, get_account_error, update_account_error};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(get_account))
        .routes(routes!(update_account))
        .routes(routes!(change_password))
}

#[utoipa::path(
    get,
    path = "/v1/profile",
    tag = "Profile",
    operation_id = "getAccount",
    summary = "Read the caller's own account",
    description = "Self-service; ownership is the caller. `avatar_url` is presigned \
                   and short-lived. Error codes: AUTHENTICATION_REQUIRED, \
                   PROFILE_NOT_FOUND, PROFILE_READ_FAILED.",
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The caller's account and credentials", body = AccountResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The account no longer exists", body = ErrorResponse),
        (status = 500, description = "The account could not be read", body = ErrorResponse)
    )
)]
async fn get_account(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<impl IntoResponse, ApiError> {
    let detail = dependencies
        .manage_account
        .get_account(&context)
        .await
        .map_err(get_account_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::profile::account(
            detail.user,
            detail.credentials,
            detail.avatar_url,
        ),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/profile",
    tag = "Profile",
    operation_id = "updateAccount",
    summary = "Update the caller's own name, bio, or contact fields",
    description = "Self-service. An absent or null field is unchanged; an empty \
                   string clears a contact field. Changing the email clears its \
                   verification and any pending reset. Error codes: \
                   AUTHENTICATION_REQUIRED, USER_NAME_TOO_SHORT, USER_NAME_TOO_LONG, \
                   USER_BIO_TOO_LONG, PROFILE_NOT_FOUND, PROFILE_UPDATE_FAILED.",
    request_body = UpdateAccountRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated account", body = AccountResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The account no longer exists", body = ErrorResponse),
        (status = 500, description = "The account could not be updated", body = ErrorResponse)
    )
)]
async fn update_account(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<UpdateAccountRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let detail = dependencies
        .manage_account
        .update_account(&context, request.into())
        .await
        .map_err(update_account_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::profile::account(
            detail.user,
            detail.credentials,
            detail.avatar_url,
        ),
    ))
}

#[utoipa::path(
    put,
    path = "/v1/profile/password",
    tag = "Profile",
    operation_id = "changePassword",
    summary = "Change the caller's own password",
    description = "Self-service. Requires the current password and applies the \
                   password policy. Error codes: AUTHENTICATION_REQUIRED, \
                   PASSWORD_TOO_SHORT, PASSWORD_TOO_LONG, PASSWORD_MISSING_UPPERCASE, \
                   PASSWORD_MISSING_LOWERCASE, PASSWORD_MISSING_DIGIT, \
                   PASSWORD_MISSING_SYMBOL, CURRENT_PASSWORD_INCORRECT, \
                   CREDENTIALS_NOT_FOUND, PASSWORD_CHANGE_FAILED.",
    request_body = ChangePasswordRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The password was changed"),
        (status = 400, description = "The current or new password is invalid", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The credentials no longer exist", body = ErrorResponse),
        (status = 500, description = "The password could not be changed", body = ErrorResponse)
    )
)]
async fn change_password(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<ChangePasswordRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    dependencies
        .change_password
        .change_password(&context, request.into())
        .await
        .map_err(change_password_error)?;

    Ok(StatusCode::NO_CONTENT)
}
