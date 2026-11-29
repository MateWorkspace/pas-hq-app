use crate::domain::models::{PasswordError, RepositoryError, UsecaseError, ValidatorError};
use crate::presentation::http::dto::response::error::ApiError;

fn password_validation_error(error: &UsecaseError) -> Option<ApiError> {
    let (code, message) = match error {
        UsecaseError::Validation(ValidatorError::PasswordTooShort) => {
            ("PASSWORD_TOO_SHORT", "at least 8 characters")
        }
        UsecaseError::Validation(ValidatorError::PasswordTooLong) => {
            ("PASSWORD_TOO_LONG", "at most 72 characters")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingUppercase) => {
            ("PASSWORD_MISSING_UPPERCASE", "needs an uppercase letter")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingLowercase) => {
            ("PASSWORD_MISSING_LOWERCASE", "needs a lowercase letter")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingDigit) => {
            ("PASSWORD_MISSING_DIGIT", "needs a number")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingSymbol) => {
            ("PASSWORD_MISSING_SYMBOL", "needs a symbol")
        }
        _ => return None,
    };

    Some(ApiError::bad_request(code, message))
}

pub(crate) fn create_user_error(error: UsecaseError) -> ApiError {
    if let Some(mapped) = password_validation_error(&error) {
        return mapped;
    }

    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to create users.",
        ),
        UsecaseError::Validation(ValidatorError::UserNameTooShort) => {
            ApiError::bad_request("USER_NAME_TOO_SHORT", "at least 3 characters")
        }
        UsecaseError::Validation(ValidatorError::UserNameTooLong) => {
            ApiError::bad_request("USER_NAME_TOO_LONG", "at most 100 characters")
        }
        UsecaseError::Validation(ValidatorError::UserBioTooLong) => {
            ApiError::bad_request("USER_BIO_TOO_LONG", "at most 1000 characters")
        }
        UsecaseError::Validation(ValidatorError::UsernameTooShort) => {
            ApiError::bad_request("USERNAME_TOO_SHORT", "at least 3 characters")
        }
        UsecaseError::Validation(ValidatorError::UsernameTooLong) => {
            ApiError::bad_request("USERNAME_TOO_LONG", "at most 32 characters")
        }
        UsecaseError::Validation(ValidatorError::UsernameInvalid) => ApiError::bad_request(
            "USERNAME_INVALID",
            "letters, numbers, dots, dashes, underscores only",
        ),
        UsecaseError::Repository(RepositoryError::UserRoleNotFound) => ApiError::not_found(
            "ROLE_NOT_FOUND",
            "The role you assigned to this user does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::BaseAuthUsernameConflict) => {
            ApiError::conflict("USERNAME_TAKEN", "That username is already in use.")
        }
        UsecaseError::Repository(RepositoryError::BaseAuthEmailConflict) => {
            ApiError::conflict("EMAIL_TAKEN", "That email address is already in use.")
        }
        UsecaseError::Repository(RepositoryError::BaseAuthPhoneConflict) => {
            ApiError::conflict("PHONE_TAKEN", "That phone number is already in use.")
        }
        UsecaseError::Password(PasswordError::HashFailed) => ApiError::internal(
            "USER_CREATE_FAILED",
            "We could not secure the password right now. Please try again.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "USER_CREATE_FAILED",
            "The user could not be created right now. Please try again.",
        ),
        other => ApiError::internal(
            "USER_CREATE_FAILED",
            format!("The user could not be created. ({})", other.code()),
        ),
    }
}

pub(crate) fn update_user_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to update users.",
        ),
        UsecaseError::Validation(ValidatorError::UserNameTooShort) => {
            ApiError::bad_request("USER_NAME_TOO_SHORT", "at least 3 characters")
        }
        UsecaseError::Validation(ValidatorError::UserNameTooLong) => {
            ApiError::bad_request("USER_NAME_TOO_LONG", "at most 100 characters")
        }
        UsecaseError::Validation(ValidatorError::UserBioTooLong) => {
            ApiError::bad_request("USER_BIO_TOO_LONG", "at most 1000 characters")
        }
        UsecaseError::Repository(RepositoryError::UserNotFound) => ApiError::not_found(
            "USER_NOT_FOUND",
            "The user you tried to update does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::UserRoleNotFound) => ApiError::not_found(
            "ROLE_NOT_FOUND",
            "The role you assigned to this user does not exist.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "USER_UPDATE_FAILED",
            "The user could not be updated right now. Please try again.",
        ),
        other => ApiError::internal(
            "USER_UPDATE_FAILED",
            format!("The user could not be updated. ({})", other.code()),
        ),
    }
}

pub(crate) fn delete_user_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to delete users.",
        ),
        UsecaseError::Repository(RepositoryError::UserNotFound) => ApiError::not_found(
            "USER_NOT_FOUND",
            "The user you tried to delete does not exist.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "USER_DELETE_FAILED",
            "The user could not be deleted right now. Please try again.",
        ),
        other => ApiError::internal(
            "USER_DELETE_FAILED",
            format!("The user could not be deleted. ({})", other.code()),
        ),
    }
}

pub(crate) fn list_users_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view users.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "USER_LIST_FAILED",
            "The users could not be listed right now. Please try again.",
        ),
        other => ApiError::internal(
            "USER_LIST_FAILED",
            format!("The users could not be listed. ({})", other.code()),
        ),
    }
}

pub(crate) fn get_user_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view this user.",
        ),
        UsecaseError::Repository(RepositoryError::UserNotFound) => {
            ApiError::not_found("USER_NOT_FOUND", "The user you requested does not exist.")
        }
        UsecaseError::Repository(_) => ApiError::internal(
            "USER_READ_FAILED",
            "The user could not be read right now. Please try again.",
        ),
        other => ApiError::internal(
            "USER_READ_FAILED",
            format!("The user could not be read. ({})", other.code()),
        ),
    }
}

pub(crate) fn reset_password_error(error: UsecaseError) -> ApiError {
    if let Some(mapped) = password_validation_error(&error) {
        return mapped;
    }

    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to reset user passwords.",
        ),
        UsecaseError::Repository(RepositoryError::BaseAuthNotFound) => ApiError::not_found(
            "CREDENTIALS_NOT_FOUND",
            "This user has no password credentials.",
        ),
        _ => ApiError::internal(
            "USER_PASSWORD_RESET_FAILED",
            "The password could not be reset right now. Please try again.",
        ),
    }
}
