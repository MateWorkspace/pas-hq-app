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
            access::role::{
                CreateRoleRequest, GrantPermissionRequest, ListRolesQuery, UpdateRoleRequest,
            },
            path::IdPath,
        },
        response::{
            access::{PermissionSlugListResponse, RoleListResponse, RoleResponse},
            error::{ApiError, ErrorResponse},
            page::PageResponse,
        },
    },
    middleware::RequestContext,
};

use super::role_errmap::{
    create_role_error, delete_role_error, get_role_permissions_error, grant_permission_error,
    list_roles_error, revoke_permission_error, update_role_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_roles))
        .routes(routes!(create_role))
        .routes(routes!(update_role))
        .routes(routes!(delete_role))
        .routes(routes!(get_role_permissions))
        .routes(routes!(grant_permission))
        .routes(routes!(revoke_permission))
}

#[utoipa::path(
    post,
    path = "/v1/roles",
    tag = "Roles",
    operation_id = "createRole",
    summary = "Create a role",
    description = "Requires `role:create`. Error codes: PERMISSION_DENIED, \
                   ROLE_SLUG_TOO_SHORT, ROLE_SLUG_TOO_LONG, ROLE_SLUG_INVALID, \
                   ROLE_NAME_TOO_SHORT, ROLE_NAME_TOO_LONG, ROLE_DESCRIPTION_TOO_LONG, \
                   ROLE_SLUG_TAKEN, ROLE_CONFLICT, ROLE_CREATE_FAILED.",
    request_body = CreateRoleRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The created role", body = RoleResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks role:create", body = ErrorResponse),
        (status = 409, description = "The slug is taken or another role conflict occurred", body = ErrorResponse),
        (status = 500, description = "The role could not be created", body = ErrorResponse)
    )
)]
async fn create_role(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateRoleRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let role = dependencies
        .manage_role
        .create_role(&context, request.into())
        .await
        .map_err(create_role_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::access::role(role)),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/roles/{id}",
    tag = "Roles",
    operation_id = "updateRole",
    summary = "Update a role's name, description, or default flag",
    description = "Requires `role:update`. Error codes: PERMISSION_DENIED, \
                   ROLE_NAME_TOO_SHORT, ROLE_NAME_TOO_LONG, ROLE_DESCRIPTION_TOO_LONG, \
                   ROLE_NOT_FOUND, ROLE_CONFLICT, ROLE_UPDATE_FAILED.",
    params(IdPath),
    request_body = UpdateRoleRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated role", body = RoleResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks role:update", body = ErrorResponse),
        (status = 404, description = "The role does not exist", body = ErrorResponse),
        (status = 409, description = "The update conflicts with another role", body = ErrorResponse),
        (status = 500, description = "The role could not be updated", body = ErrorResponse)
    )
)]
async fn update_role(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateRoleRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let role = dependencies
        .manage_role
        .update_role(&context, request.into_update(path.id))
        .await
        .map_err(update_role_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::access::role(role),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/roles/{id}",
    tag = "Roles",
    operation_id = "deleteRole",
    summary = "Delete a role",
    description = "Requires `role:delete`. A role still assigned to users is refused. \
                   Error codes: PERMISSION_DENIED, ROLE_NOT_FOUND, ROLE_IN_USE, \
                   ROLE_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The role was deleted"),
        (status = 403, description = "The caller lacks role:delete", body = ErrorResponse),
        (status = 404, description = "The role does not exist", body = ErrorResponse),
        (status = 409, description = "The role is still in use", body = ErrorResponse),
        (status = 500, description = "The role could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_role(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_role
        .delete_role(&context, path.id)
        .await
        .map_err(delete_role_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/v1/roles",
    tag = "Roles",
    operation_id = "listRoles",
    summary = "List roles",
    description = "Requires `role:list`. Error codes: PERMISSION_DENIED, \
                   ROLE_LIST_FAILED.",
    params(ListRolesQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of roles", body = RoleListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks role:list", body = ErrorResponse),
        (status = 500, description = "The roles could not be read", body = ErrorResponse)
    )
)]
async fn list_roles(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListRolesQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(request) = query?;
    let page =
        crate::presentation::http::dto::request::page::page_from(request.limit, request.offset);

    let roles = dependencies
        .manage_role
        .list_roles(&context, request.into_list())
        .await
        .map_err(list_roles_error)?;

    let roles_total = roles.total;

    Ok(Json(RoleListResponse {
        data: roles
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::access::role)
            .collect(),
        page: PageResponse::new(page, roles_total),
    }))
}

#[utoipa::path(
    get,
    path = "/v1/roles/{id}/permissions",
    tag = "Roles",
    operation_id = "getRolePermissions",
    summary = "List the permission slugs granted to a role",
    description = "Requires `role:list`. Error codes: PERMISSION_DENIED, \
                   ROLE_PERMISSIONS_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The role's permission slugs", body = PermissionSlugListResponse),
        (status = 403, description = "The caller lacks role:list", body = ErrorResponse),
        (status = 500, description = "The grants could not be read", body = ErrorResponse)
    )
)]
async fn get_role_permissions(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let slugs = dependencies
        .manage_role
        .get_role_permissions(&context, path.id)
        .await
        .map_err(get_role_permissions_error)?;

    Ok(Json(PermissionSlugListResponse { data: slugs }))
}

#[utoipa::path(
    post,
    path = "/v1/roles/{id}/permissions",
    tag = "Roles",
    operation_id = "grantRolePermission",
    summary = "Grant one permission to a role",
    description = "Requires `role:grant`. Error codes: PERMISSION_DENIED, \
                   PERMISSION_ALREADY_GRANTED, ROLE_NOT_FOUND, PERMISSION_NOT_FOUND, \
                   PERMISSION_GRANT_FAILED.",
    params(IdPath),
    request_body = GrantPermissionRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The grant was added"),
        (status = 403, description = "The caller lacks role:grant", body = ErrorResponse),
        (status = 404, description = "The role or permission does not exist", body = ErrorResponse),
        (status = 409, description = "The permission is already granted", body = ErrorResponse),
        (status = 500, description = "The grant could not be added", body = ErrorResponse)
    )
)]
async fn grant_permission(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<GrantPermissionRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    dependencies
        .manage_role
        .grant_permission(&context, request.into_grant(path.id))
        .await
        .map_err(grant_permission_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/v1/roles/{id}/permissions/{permission_id}",
    tag = "Roles",
    operation_id = "revokeRolePermission",
    summary = "Revoke one permission from a role",
    description = "Requires `role:grant`. Error codes: PERMISSION_DENIED, \
                   PERMISSION_GRANT_NOT_FOUND, PERMISSION_REVOKE_FAILED.",
    params(RolePermissionPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The grant was removed"),
        (status = 403, description = "The caller lacks role:grant", body = ErrorResponse),
        (status = 404, description = "The role, permission, or grant does not exist", body = ErrorResponse),
        (status = 500, description = "The grant could not be removed", body = ErrorResponse)
    )
)]
async fn revoke_permission(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<RolePermissionPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_role
        .revoke_permission(
            &context,
            crate::domain::usecases::access::role::GrantPermission {
                role_id: path.id,
                permission_id: path.permission_id,
            },
        )
        .await
        .map_err(revoke_permission_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// Both segments of `/roles/{id}/permissions/{permission_id}`.
///
/// Declared as one struct rather than a `(IdPath, PermissionIdPath)` tuple: the
/// tuple form asked `IdPath` to decode the *second* segment, which carries
/// `permission_id` and no `id`, so axum rejected every revoke with
/// `REQUEST_PATH_INVALID` before the handler ran. Field names must match the
/// route's parameter names for the same reason.
#[derive(utoipa::ToSchema, utoipa::IntoParams, Clone, Copy, Debug, serde::Deserialize)]
#[into_params(parameter_in = Path)]
pub struct RolePermissionPath {
    pub id: i64,
    pub permission_id: i64,
}
