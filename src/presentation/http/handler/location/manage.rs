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
            inventory::location::{
                CreateLocationRequest, ListLocationsQuery, UpdateLocationRequest,
            },
            path::IdPath,
        },
        response::{
            error::{ApiError, ErrorResponse},
            location::{LocationListResponse, LocationResponse},
            page::PageResponse,
        },
    },
    middleware::RequestContext,
};

use super::location_errmap::{
    create_location_error, deactivate_location_error, delete_location_error, get_location_error,
    list_locations_error, update_location_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_locations))
        .routes(routes!(create_location))
        .routes(routes!(get_location))
        .routes(routes!(update_location))
        .routes(routes!(delete_location))
        .routes(routes!(deactivate_location))
}

#[utoipa::path(
    post,
    path = "/v1/locations",
    tag = "Locations",
    operation_id = "createLocation",
    summary = "Create a store or warehouse",
    description = "Requires `location:create`. `kind` is store or warehouse. The \
                   address is one free-text line and coordinates are optional and \
                   independent. Error codes: LOCATION_KIND_INVALID, PERMISSION_DENIED, \
                   LOCATION_NAME_TOO_SHORT, LOCATION_NAME_TOO_LONG, \
                   LOCATION_DESCRIPTION_TOO_LONG, LOCATION_ADDRESS_TOO_LONG, \
                   LOCATION_NAME_TAKEN, LOCATION_CREATE_FAILED.",
    request_body = CreateLocationRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The created site", body = LocationResponse),
        (status = 400, description = "A field or kind is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks location:create", body = ErrorResponse),
        (status = 409, description = "A site with that name already exists", body = ErrorResponse),
        (status = 500, description = "The site could not be created", body = ErrorResponse)
    )
)]
async fn create_location(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateLocationRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let request = request.into_create().map_err(|message| {
        ApiError::bad_request("LOCATION_KIND_INVALID", format!("The {message}."))
    })?;

    let location = dependencies
        .manage_location
        .create_location(&context, request)
        .await
        .map_err(create_location_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::inventory::location(location)),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/locations/{id}",
    tag = "Locations",
    operation_id = "updateLocation",
    summary = "Update a site's identity, address, coordinates, or active state",
    description = "Requires `location:update`. Error codes: LOCATION_KIND_INVALID, \
                   PERMISSION_DENIED, LOCATION_NAME_TOO_SHORT, LOCATION_NAME_TOO_LONG, \
                   LOCATION_DESCRIPTION_TOO_LONG, LOCATION_ADDRESS_TOO_LONG, \
                   LOCATION_NOT_FOUND, LOCATION_NAME_TAKEN, LOCATION_UPDATE_FAILED.",
    params(IdPath),
    request_body = UpdateLocationRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated site", body = LocationResponse),
        (status = 400, description = "A field or kind is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks location:update", body = ErrorResponse),
        (status = 404, description = "The site does not exist", body = ErrorResponse),
        (status = 409, description = "A site with that name already exists", body = ErrorResponse),
        (status = 500, description = "The site could not be updated", body = ErrorResponse)
    )
)]
async fn update_location(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateLocationRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let request = request.into_update(path.id).map_err(|message| {
        ApiError::bad_request("LOCATION_KIND_INVALID", format!("The {message}."))
    })?;

    let location = dependencies
        .manage_location
        .update_location(&context, request)
        .await
        .map_err(update_location_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::inventory::location(location),
    ))
}

#[utoipa::path(
    post,
    path = "/v1/locations/{id}/deactivate",
    tag = "Locations",
    operation_id = "deactivateLocation",
    summary = "Close a site without deleting its history",
    description = "Requires `location:update`. Sets `is_active` false. Error codes: \
                   PERMISSION_DENIED, LOCATION_NOT_FOUND, LOCATION_DEACTIVATE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The closed site", body = LocationResponse),
        (status = 403, description = "The caller lacks location:update", body = ErrorResponse),
        (status = 404, description = "The site does not exist", body = ErrorResponse),
        (status = 500, description = "The site could not be closed", body = ErrorResponse)
    )
)]
async fn deactivate_location(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let location = dependencies
        .manage_location
        .deactivate_location(&context, path.id)
        .await
        .map_err(deactivate_location_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::inventory::location(location),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/locations/{id}",
    tag = "Locations",
    operation_id = "deleteLocation",
    summary = "Delete a site, cascading its stock and price overrides",
    description = "Requires `location:delete`. Stock and price overrides cascade; \
                   movement history survives with its location-name snapshot. Error \
                   codes: PERMISSION_DENIED, LOCATION_NOT_FOUND, \
                   LOCATION_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The site was deleted"),
        (status = 403, description = "The caller lacks location:delete", body = ErrorResponse),
        (status = 404, description = "The site does not exist", body = ErrorResponse),
        (status = 500, description = "The site could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_location(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_location
        .delete_location(&context, path.id)
        .await
        .map_err(delete_location_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/v1/locations",
    tag = "Locations",
    operation_id = "listLocations",
    summary = "List stores and warehouses",
    description = "Requires `location:list`. `name_contains` matches the name and the \
                   address. Error codes: LOCATION_KIND_INVALID, PERMISSION_DENIED, \
                   LOCATION_LIST_FAILED.",
    params(ListLocationsQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of sites", body = LocationListResponse),
        (status = 400, description = "The kind filter is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks location:list", body = ErrorResponse),
        (status = 500, description = "The sites could not be read", body = ErrorResponse)
    )
)]
async fn list_locations(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListLocationsQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(request) = query?;
    let page =
        crate::presentation::http::dto::request::page::page_from(request.limit, request.offset);

    let request = request.into_list().map_err(|message| {
        ApiError::bad_request("LOCATION_KIND_INVALID", format!("The {message}."))
    })?;

    let locations = dependencies
        .manage_location
        .list_locations(&context, request)
        .await
        .map_err(list_locations_error)?;

    let locations_total = locations.total;

    Ok(Json(LocationListResponse {
        data: locations
            .items
            .into_iter()
            .map(crate::presentation::http::dto::response::inventory::location)
            .collect(),
        page: PageResponse::new(page, locations_total),
    }))
}

#[utoipa::path(
    get,
    path = "/v1/locations/{id}",
    tag = "Locations",
    operation_id = "getLocation",
    summary = "Read one site",
    description = "Requires `location:get`. Error codes: PERMISSION_DENIED, \
                   LOCATION_NOT_FOUND, LOCATION_READ_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The site", body = LocationResponse),
        (status = 403, description = "The caller lacks location:get", body = ErrorResponse),
        (status = 404, description = "The site does not exist", body = ErrorResponse),
        (status = 500, description = "The site could not be read", body = ErrorResponse)
    )
)]
async fn get_location(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let location = dependencies
        .manage_location
        .get_location(&context, path.id)
        .await
        .map_err(get_location_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::inventory::location(location),
    ))
}
