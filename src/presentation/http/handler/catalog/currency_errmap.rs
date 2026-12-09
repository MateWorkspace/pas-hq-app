use crate::domain::models::{RepositoryError, UsecaseError, ValidatorError};
use crate::presentation::http::dto::response::error::ApiError;

/// An invalid code, a missing product, or no provider answering.
pub(crate) fn currency_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to do that.",
        ),
        UsecaseError::Validation(ValidatorError::ProductCurrencyInvalid) => ApiError::bad_request(
            "PRODUCT_CURRENCY_INVALID",
            "That currency is not supported.",
        ),
        UsecaseError::Repository(RepositoryError::ProductNotFound) => ApiError::not_found(
            "PRODUCT_NOT_FOUND",
            "The product you tried to change does not exist.",
        ),
        UsecaseError::ExchangeRateUnavailable { from, to } => ApiError::service_unavailable(
            "EXCHANGE_RATE_UNAVAILABLE",
            format!(
                "No exchange rate is available for {from} to {to} right now. The currency was not changed."
            ),
        ),
        UsecaseError::Repository(_) | UsecaseError::Database(_) => ApiError::internal(
            "CURRENCY_CHANGE_FAILED",
            "The currency could not be changed right now. Please try again.",
        ),
        other => ApiError::internal(
            "CURRENCY_CHANGE_FAILED",
            format!("The currency could not be changed. ({})", other.code()),
        ),
    }
}
