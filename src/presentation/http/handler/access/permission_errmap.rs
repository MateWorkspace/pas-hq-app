use crate::domain::models::UsecaseError;
use crate::presentation::http::dto::response::error::ApiError;

pub(crate) fn list_permissions_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view permissions.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PERMISSION_LIST_FAILED",
            "The permissions could not be listed right now. Please try again.",
        ),
        other => ApiError::internal(
            "PERMISSION_LIST_FAILED",
            format!("The permissions could not be listed. ({})", other.code()),
        ),
    }
}

pub(crate) fn list_grouped_permissions_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view permissions.",
        ),
        _ => ApiError::internal(
            "PERMISSION_GROUP_LIST_FAILED",
            "The grouped permissions could not be listed right now. Please try again.",
        ),
    }
}
