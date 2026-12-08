use crate::domain::models::{RepositoryError, StorageError, UsecaseError, ValidatorError};
use crate::presentation::http::dto::response::error::ApiError;

/// The failure modes every image operation shares.
///
/// One function per handler would repeat this list eight times, and the list is the
/// same because the operations differ only in which scope they address. The
/// operation-specific fallback code is the argument.
fn image_error(error: UsecaseError, fallback_code: &str, fallback: &'static str) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to manage these images.",
        ),
        UsecaseError::Repository(RepositoryError::ProductNotFound) => {
            ApiError::not_found("PRODUCT_NOT_FOUND", "That product does not exist.")
        }
        UsecaseError::Repository(RepositoryError::ProductSkuNotFound) => {
            ApiError::not_found("PRODUCT_SKU_NOT_FOUND", "That product SKU does not exist.")
        }
        UsecaseError::Repository(RepositoryError::ProductImageNotFound) => ApiError::not_found(
            "PRODUCT_IMAGE_NOT_FOUND",
            "That product image does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::ProductSkuImageNotFound) => ApiError::not_found(
            "PRODUCT_SKU_IMAGE_NOT_FOUND",
            "That product SKU image does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::ProductImageOrderInvalid) => {
            ApiError::bad_request(
                "PRODUCT_IMAGE_ORDER_INVALID",
                "The order must list every image of this gallery exactly once.",
            )
        }
        UsecaseError::Repository(RepositoryError::ProductImagePositionConflict) => {
            ApiError::conflict(
                "PRODUCT_IMAGE_POSITION_CONFLICT",
                "Another image already holds that position.",
            )
        }
        UsecaseError::Validation(ValidatorError::ImageAltTextTooLong) => {
            ApiError::bad_request("IMAGE_ALT_TEXT_TOO_LONG", "at most 200 characters")
        }
        UsecaseError::Storage(StorageError::NotConfigured) => ApiError::bad_request(
            "STORAGE_NOT_CONFIGURED",
            "Image storage is not configured for this deployment.",
        ),
        UsecaseError::Storage(StorageError::WriteFailed) => ApiError::bad_request(
            "IMAGE_INVALID",
            "That file is not a JPEG, PNG, or WebP image within the allowed size.",
        ),
        UsecaseError::Storage(_) => ApiError::internal(
            fallback_code,
            "The image storage did not complete the request. Please try again.",
        ),
        _ => ApiError::internal(fallback_code, fallback),
    }
}

pub(crate) fn list_images_error(error: UsecaseError) -> ApiError {
    image_error(
        error,
        "IMAGE_LIST_FAILED",
        "The images could not be read right now.",
    )
}

pub(crate) fn upload_image_error(error: UsecaseError) -> ApiError {
    // A full gallery is not a malformed request: the upload is valid, there is just
    // no room, which is what 409 means.
    if let UsecaseError::ImageLimitReached { scope, limit } = &error {
        return ApiError::conflict(
            "IMAGE_LIMIT_REACHED",
            format!(
                "A {} gallery holds at most {limit} pictures. Remove one before adding another.",
                scope.label()
            ),
        );
    }

    image_error(
        error,
        "IMAGE_UPLOAD_FAILED",
        "The image could not be uploaded right now.",
    )
}

pub(crate) fn update_image_error(error: UsecaseError) -> ApiError {
    image_error(
        error,
        "IMAGE_UPDATE_FAILED",
        "The image could not be updated right now.",
    )
}

pub(crate) fn reorder_images_error(error: UsecaseError) -> ApiError {
    image_error(
        error,
        "IMAGE_REORDER_FAILED",
        "The images could not be reordered right now.",
    )
}

pub(crate) fn remove_image_error(error: UsecaseError) -> ApiError {
    image_error(
        error,
        "IMAGE_REMOVE_FAILED",
        "The image could not be removed right now.",
    )
}
