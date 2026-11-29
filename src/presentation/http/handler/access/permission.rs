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
        request::access::user::ListPermissionsQuery,
        response::{
            access::{PermissionGroupListResponse, PermissionListResponse, permission_group},
            error::ApiError,
            page::PageResponse,
        },
    },
    middleware::RequestContext,
};

use super::permission_errmap::{list_grouped_permissions_error, list_permissions_error};

pub(crate) fn routes() -> Router<Arc<Dependencies>> {
    Router::new()
        .route("/v1/permissions", get(list_permissions))
        .route("/v1/permissions/grouped", get(list_grouped_permissions))
}

async fn list_grouped_permissions(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<Json<PermissionGroupListResponse>, ApiError> {
    let groups = dependencies
        .manage_permission
        .list_grouped_permissions(&context)
        .await
        .map_err(list_grouped_permissions_error)?;

    Ok(Json(PermissionGroupListResponse {
        data: groups.into_iter().map(permission_group).collect(),
    }))
}

async fn list_permissions(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListPermissionsQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(request) = query?;
    let page =
        crate::presentation::http::dto::request::page::page_from(request.limit, request.offset);

    let permissions = dependencies
        .manage_permission
        .list_permissions(&context, request.into_list())
        .await
        .map_err(list_permissions_error)?;

    let permissions_total = permissions.total;

    Ok(Json(PermissionListResponse {
        data: permissions
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::access::permission)
            .collect(),
        page: PageResponse::new(page, permissions_total),
    }))
}
