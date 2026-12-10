use std::sync::Arc;

use axum::{
    Json,
    extract::{Multipart, State},
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    dto::{
        request::profile::AvatarUploadRequest,
        response::{
            error::{ApiError, ErrorResponse},
            profile::AvatarResponse,
        },
    },
    middleware::RequestContext,
};

use super::profile_errmap::{remove_avatar_error, upload_avatar_error};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(upload_avatar))
        .routes(routes!(remove_avatar))
}

/// Ceiling on the whole multipart body.
///
/// A little above the decoded limit so headers and the boundary do not consume the
/// allowance, and enforced at the extractor so an oversized upload is rejected
/// before it is buffered.
const MAX_BODY_BYTES: usize = 6 * 1024 * 1024;

#[utoipa::path(
    put,
    path = "/v1/profile/avatar",
    tag = "Profile",
    operation_id = "uploadAvatar",
    summary = "Replace the caller's profile picture",
    description = "Multipart with a required `avatar` part (JPEG or PNG, decoded at \
                   most 5 MiB). The returned URL is presigned and short-lived. Error \
                   codes: AVATAR_INVALID, AUTHENTICATION_REQUIRED, AVATAR_UNAVAILABLE, \
                   AVATAR_UPLOAD_FAILED.",
    request_body(content = AvatarUploadRequest, content_type = "multipart/form-data"),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The new picture's URL", body = AvatarResponse),
        (status = 400, description = "The image is missing or invalid, or storage is unavailable", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 500, description = "The picture could not be stored", body = ErrorResponse)
    )
)]
async fn upload_avatar(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
    let mut content: Option<Vec<u8>> = None;
    let mut content_type = String::new();

    while let Some(field) = multipart.next_field().await.map_err(upload_avatar_error)? {
        if field.name() != Some("avatar") {
            // Unknown parts are ignored rather than rejected: a browser may append
            // its own fields, and failing on them would be brittle.
            continue;
        }

        content_type = field.content_type().unwrap_or_default().to_owned();
        let bytes = field.bytes().await.map_err(upload_avatar_error)?;
        if bytes.len() > MAX_BODY_BYTES {
            return Err(upload_avatar_error(
                crate::domain::models::UsecaseError::Storage(
                    crate::domain::models::StorageError::WriteFailed,
                ),
            ));
        }
        content = Some(bytes.to_vec());
    }

    let content = content.ok_or_else(|| {
        upload_avatar_error(crate::domain::models::UsecaseError::Storage(
            crate::domain::models::StorageError::WriteFailed,
        ))
    })?;

    let result = dependencies
        .manage_avatar
        .upload_avatar(
            &context,
            crate::domain::usecases::profile::avatar::UploadAvatar {
                content,
                content_type,
            },
        )
        .await
        .map_err(upload_avatar_error)?;

    Ok(Json(AvatarResponse { url: result.url }))
}

#[utoipa::path(
    delete,
    path = "/v1/profile/avatar",
    tag = "Profile",
    operation_id = "removeAvatar",
    summary = "Remove the caller's profile picture",
    description = "Error codes: AUTHENTICATION_REQUIRED, AVATAR_UNAVAILABLE, \
                   AVATAR_REMOVE_FAILED.",
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The picture was removed"),
        (status = 400, description = "Storage is unavailable", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 500, description = "The picture could not be removed", body = ErrorResponse)
    )
)]
async fn remove_avatar(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<impl IntoResponse, ApiError> {
    dependencies
        .manage_avatar
        .remove_avatar(&context)
        .await
        .map_err(remove_avatar_error)?;

    Ok(StatusCode::NO_CONTENT)
}
