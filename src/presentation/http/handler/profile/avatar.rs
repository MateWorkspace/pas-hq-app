use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Multipart, State},
    http::StatusCode,
    response::IntoResponse,
    routing::put,
};

use crate::presentation::http::{
    Dependencies,
    dto::response::{error::ApiError, profile::AvatarResponse},
    middleware::RequestContext,
};

use super::profile_errmap::{remove_avatar_error, upload_avatar_error};

pub(crate) fn routes() -> Router<Arc<Dependencies>> {
    Router::new().route(
        "/v1/profile/avatar",
        put(upload_avatar).delete(remove_avatar),
    )
}

/// Ceiling on the whole multipart body.
///
/// A little above the decoded limit so headers and the boundary do not consume the
/// allowance, and enforced at the extractor so an oversized upload is rejected
/// before it is buffered.
const MAX_BODY_BYTES: usize = 6 * 1024 * 1024;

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
