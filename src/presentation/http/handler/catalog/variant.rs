use std::sync::Arc;

use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::{
            catalog::variant::{
                CreateSelectionRequest, CreateVariantRequest, UpdateSelectionRequest,
                UpdateVariantRequest,
            },
            path::IdPath,
        },
        response::{
            catalog::{SelectionResponse, VariantResponse},
            error::{ApiError, ErrorResponse},
        },
    },
    middleware::RequestContext,
};

use super::variant_errmap::{
    create_selection_error, create_variant_error, delete_selection_error, delete_variant_error,
    list_selections_error, list_variants_error, update_selection_error, update_variant_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(create_variant))
        .routes(routes!(update_variant))
        .routes(routes!(delete_variant))
        .routes(routes!(list_variants))
        .routes(routes!(create_selection))
        .routes(routes!(update_selection))
        .routes(routes!(delete_selection))
        .routes(routes!(list_selections))
}

#[utoipa::path(
    post,
    path = "/v1/variants",
    tag = "Variants",
    operation_id = "createVariant",
    summary = "Add a variant dimension to a product",
    description = "Requires `variant:manage`. The change reconciles SKUs; if it would \
                   orphan existing SKUs, the request is refused unless `delete_skus` is \
                   true. Error codes: PERMISSION_DENIED, SKU_DELETION_REFUSED, \
                   PRODUCT_NOT_FOUND, VARIANT_NAME_TAKEN, VARIANT_CREATE_FAILED.",
    request_body = CreateVariantRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The created variant", body = VariantResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks variant:manage", body = ErrorResponse),
        (status = 404, description = "The product does not exist", body = ErrorResponse),
        (status = 409, description = "The SKU change needs confirmation or the name is taken", body = ErrorResponse),
        (status = 500, description = "The variant could not be created", body = ErrorResponse)
    )
)]
async fn create_variant(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateVariantRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let variant = dependencies
        .manage_variant
        .create_variant(&context, request.into())
        .await
        .map_err(create_variant_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::catalog::variant(
            variant,
        )),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/variants/{id}",
    tag = "Variants",
    operation_id = "updateVariant",
    summary = "Rename a variant dimension",
    description = "Requires `variant:manage`. Renaming does not destroy SKUs because \
                   selection keys use ids. Error codes: PERMISSION_DENIED, \
                   VARIANT_NOT_FOUND, VARIANT_NAME_TAKEN, VARIANT_UPDATE_FAILED.",
    params(IdPath),
    request_body = UpdateVariantRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated variant", body = VariantResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks variant:manage", body = ErrorResponse),
        (status = 404, description = "The variant does not exist", body = ErrorResponse),
        (status = 409, description = "The name is already used by another variant", body = ErrorResponse),
        (status = 500, description = "The variant could not be updated", body = ErrorResponse)
    )
)]
async fn update_variant(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateVariantRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let variant = dependencies
        .manage_variant
        .update_variant(&context, request.into_update(path.id))
        .await
        .map_err(update_variant_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::catalog::variant(variant),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/variants/{id}",
    tag = "Variants",
    operation_id = "deleteVariant",
    summary = "Delete a variant dimension",
    description = "Requires `variant:manage`. Error codes: PERMISSION_DENIED, \
                   VARIANT_NOT_FOUND, VARIANT_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The variant was deleted"),
        (status = 403, description = "The caller lacks variant:manage", body = ErrorResponse),
        (status = 404, description = "The variant does not exist", body = ErrorResponse),
        (status = 500, description = "The variant could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_variant(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_variant
        .delete_variant(&context, path.id)
        .await
        .map_err(delete_variant_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/v1/products/{id}/variants",
    tag = "Variants",
    operation_id = "listVariants",
    summary = "List a product's variant dimensions",
    description = "Requires `variant:manage` (even though this is a read). Returns a \
                   bare array, not a page envelope. Error codes: PERMISSION_DENIED, \
                   VARIANT_LIST_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "Every variant of the product", body = [VariantResponse]),
        (status = 403, description = "The caller lacks variant:manage", body = ErrorResponse),
        (status = 500, description = "The variants could not be read", body = ErrorResponse)
    )
)]
async fn list_variants(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let variants = dependencies
        .manage_variant
        .list_variants(&context, path.id)
        .await
        .map_err(list_variants_error)?;

    Ok(Json(
        variants
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::variant)
            .collect::<Vec<_>>(),
    ))
}

#[utoipa::path(
    post,
    path = "/v1/selections",
    tag = "Variants",
    operation_id = "createSelection",
    summary = "Add a selectable option to a variant",
    description = "Requires `selection:manage`. The change reconciles SKUs; if it \
                   would orphan existing SKUs, the request is refused unless \
                   `delete_skus` is true. Error codes: PERMISSION_DENIED, \
                   SKU_DELETION_REFUSED, VARIANT_NOT_FOUND, SELECTION_NAME_TAKEN, \
                   SELECTION_CREATE_FAILED.",
    request_body = CreateSelectionRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The created option", body = SelectionResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks selection:manage", body = ErrorResponse),
        (status = 404, description = "The variant does not exist", body = ErrorResponse),
        (status = 409, description = "The SKU change needs confirmation or the name is taken", body = ErrorResponse),
        (status = 500, description = "The option could not be created", body = ErrorResponse)
    )
)]
async fn create_selection(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateSelectionRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let selection = dependencies
        .manage_variant_selection
        .create_selection(&context, request.into())
        .await
        .map_err(create_selection_error)?;

    Ok((
        StatusCode::CREATED,
        Json(crate::presentation::http::dto::response::catalog::selection(selection)),
    ))
}

#[utoipa::path(
    patch,
    path = "/v1/selections/{id}",
    tag = "Variants",
    operation_id = "updateSelection",
    summary = "Update an option's name or description",
    description = "Requires `selection:manage`. Error codes: PERMISSION_DENIED, \
                   SELECTION_NOT_FOUND, SELECTION_NAME_TAKEN, SELECTION_UPDATE_FAILED.",
    params(IdPath),
    request_body = UpdateSelectionRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated option", body = SelectionResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks selection:manage", body = ErrorResponse),
        (status = 404, description = "The option does not exist", body = ErrorResponse),
        (status = 409, description = "The name is already used by another option", body = ErrorResponse),
        (status = 500, description = "The option could not be updated", body = ErrorResponse)
    )
)]
async fn update_selection(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateSelectionRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let selection = dependencies
        .manage_variant_selection
        .update_selection(&context, request.into_update(path.id))
        .await
        .map_err(update_selection_error)?;

    Ok(Json(
        crate::presentation::http::dto::response::catalog::selection(selection),
    ))
}

#[utoipa::path(
    delete,
    path = "/v1/selections/{id}",
    tag = "Variants",
    operation_id = "deleteSelection",
    summary = "Delete a selectable option",
    description = "Requires `selection:manage`. Error codes: PERMISSION_DENIED, \
                   SELECTION_NOT_FOUND, SELECTION_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The option was deleted"),
        (status = 403, description = "The caller lacks selection:manage", body = ErrorResponse),
        (status = 404, description = "The option does not exist", body = ErrorResponse),
        (status = 500, description = "The option could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_selection(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_variant_selection
        .delete_selection(&context, path.id)
        .await
        .map_err(delete_selection_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/v1/variants/{id}/selections",
    tag = "Variants",
    operation_id = "listSelections",
    summary = "List a variant's selectable options",
    description = "Requires `selection:manage` (even though this is a read). Returns a \
                   bare array, not a page envelope. Error codes: PERMISSION_DENIED, \
                   SELECTION_LIST_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "Every option of the variant", body = [SelectionResponse]),
        (status = 403, description = "The caller lacks selection:manage", body = ErrorResponse),
        (status = 500, description = "The options could not be read", body = ErrorResponse)
    )
)]
async fn list_selections(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let selections = dependencies
        .manage_variant_selection
        .list_selections(&context, path.id)
        .await
        .map_err(list_selections_error)?;

    Ok(Json(
        selections
            .into_iter()
            .map(crate::presentation::http::dto::response::catalog::selection)
            .collect::<Vec<_>>(),
    ))
}
