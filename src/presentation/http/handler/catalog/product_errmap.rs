use crate::domain::models::{RepositoryError, UsecaseError, ValidatorError};
use crate::presentation::http::dto::response::error::ApiError;

pub(crate) fn create_product_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to create products.",
        ),
        UsecaseError::Validation(ValidatorError::ProductBrandInvalid) => {
            ApiError::bad_request("PRODUCT_BRAND_REQUIRED", "required")
        }
        UsecaseError::Validation(ValidatorError::ProductModelInvalid) => {
            ApiError::bad_request("PRODUCT_MODEL_REQUIRED", "required")
        }
        UsecaseError::Validation(ValidatorError::ProductManufacturerInvalid) => {
            ApiError::bad_request("PRODUCT_MANUFACTURER_REQUIRED", "required")
        }
        UsecaseError::Validation(ValidatorError::ProductDescriptionTooLong) => {
            ApiError::bad_request("PRODUCT_DESCRIPTION_TOO_LONG", "at most 500 characters")
        }
        UsecaseError::Validation(ValidatorError::ProductCodeInvalid) => ApiError::bad_request(
            "PRODUCT_CODE_INVALID",
            "letters, digits, and . _ / + - only, at most 64 characters",
        ),
        UsecaseError::Validation(ValidatorError::ProductCodeRequired) => {
            ApiError::bad_request("PRODUCT_CODE_REQUIRED", "A product needs an item code.")
        }
        UsecaseError::Validation(ValidatorError::ProductBarcodeInvalid) => {
            ApiError::bad_request("PRODUCT_BARCODE_INVALID", "8 to 14 digits")
        }
        UsecaseError::Validation(ValidatorError::ProductCurrencyInvalid) => ApiError::bad_request(
            "PRODUCT_CURRENCY_INVALID",
            "a three-letter code, such as IDR",
        ),
        UsecaseError::Repository(RepositoryError::ProductBrandModelManufacturerConflict) => {
            ApiError::conflict(
                "PRODUCT_ALREADY_EXISTS",
                "A product with this brand, model, and manufacturer already exists.",
            )
        }
        UsecaseError::Repository(RepositoryError::ProductCodeConflict) => ApiError::conflict(
            "PRODUCT_CODE_CONFLICT",
            "Another product already uses this code.",
        ),
        UsecaseError::Repository(RepositoryError::ProductBarcodeConflict) => ApiError::conflict(
            "PRODUCT_BARCODE_CONFLICT",
            "Another product already uses this barcode.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PRODUCT_CREATE_FAILED",
            "The product could not be created right now. Please try again.",
        ),
        other => ApiError::internal(
            "PRODUCT_CREATE_FAILED",
            format!("The product could not be created. ({})", other.code()),
        ),
    }
}

pub(crate) fn update_product_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to update products.",
        ),
        UsecaseError::Validation(ValidatorError::ProductBrandInvalid) => {
            ApiError::bad_request("PRODUCT_BRAND_REQUIRED", "required")
        }
        UsecaseError::Validation(ValidatorError::ProductModelInvalid) => {
            ApiError::bad_request("PRODUCT_MODEL_REQUIRED", "required")
        }
        UsecaseError::Validation(ValidatorError::ProductManufacturerInvalid) => {
            ApiError::bad_request("PRODUCT_MANUFACTURER_REQUIRED", "required")
        }
        UsecaseError::Validation(ValidatorError::ProductDescriptionTooLong) => {
            ApiError::bad_request("PRODUCT_DESCRIPTION_TOO_LONG", "at most 500 characters")
        }
        UsecaseError::Validation(ValidatorError::ProductCodeInvalid) => ApiError::bad_request(
            "PRODUCT_CODE_INVALID",
            "letters, digits, and . _ / + - only, at most 64 characters",
        ),
        UsecaseError::Validation(ValidatorError::ProductCodeRequired) => {
            ApiError::bad_request("PRODUCT_CODE_REQUIRED", "A product needs an item code.")
        }
        UsecaseError::Validation(ValidatorError::ProductBarcodeInvalid) => {
            ApiError::bad_request("PRODUCT_BARCODE_INVALID", "8 to 14 digits")
        }
        UsecaseError::Validation(ValidatorError::ProductCurrencyInvalid) => ApiError::bad_request(
            "PRODUCT_CURRENCY_INVALID",
            "a three-letter code, such as IDR",
        ),
        UsecaseError::Validation(ValidatorError::ProductCurrencyLocked) => ApiError::bad_request(
            "PRODUCT_CURRENCY_LOCKED",
            "The currency cannot change while the product has prices.",
        ),
        UsecaseError::Repository(RepositoryError::ProductNotFound) => ApiError::not_found(
            "PRODUCT_NOT_FOUND",
            "The product you tried to update does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::ProductBrandModelManufacturerConflict) => {
            ApiError::conflict(
                "PRODUCT_ALREADY_EXISTS",
                "Another product already uses this brand, model, and manufacturer.",
            )
        }
        UsecaseError::Repository(RepositoryError::ProductCodeConflict) => ApiError::conflict(
            "PRODUCT_CODE_CONFLICT",
            "Another product already uses this code.",
        ),
        UsecaseError::Repository(RepositoryError::ProductBarcodeConflict) => ApiError::conflict(
            "PRODUCT_BARCODE_CONFLICT",
            "Another product already uses this barcode.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PRODUCT_UPDATE_FAILED",
            "The product could not be updated right now. Please try again.",
        ),
        other => ApiError::internal(
            "PRODUCT_UPDATE_FAILED",
            format!("The product could not be updated. ({})", other.code()),
        ),
    }
}

pub(crate) fn delete_product_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to delete products.",
        ),
        UsecaseError::Repository(RepositoryError::ProductNotFound) => ApiError::not_found(
            "PRODUCT_NOT_FOUND",
            "The product you tried to delete does not exist.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PRODUCT_DELETE_FAILED",
            "The product could not be deleted right now. Please try again.",
        ),
        other => ApiError::internal(
            "PRODUCT_DELETE_FAILED",
            format!("The product could not be deleted. ({})", other.code()),
        ),
    }
}

pub(crate) fn list_products_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view products.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PRODUCT_LIST_FAILED",
            "The products could not be listed right now. Please try again.",
        ),
        other => ApiError::internal(
            "PRODUCT_LIST_FAILED",
            format!("The products could not be listed. ({})", other.code()),
        ),
    }
}

pub(crate) fn get_product_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view this product.",
        ),
        UsecaseError::Repository(RepositoryError::ProductNotFound) => ApiError::not_found(
            "PRODUCT_NOT_FOUND",
            "The product you requested does not exist.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PRODUCT_READ_FAILED",
            "The product could not be read right now. Please try again.",
        ),
        other => ApiError::internal(
            "PRODUCT_READ_FAILED",
            format!("The product could not be read. ({})", other.code()),
        ),
    }
}
