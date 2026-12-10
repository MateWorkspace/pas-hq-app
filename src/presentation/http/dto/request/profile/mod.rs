use serde::Deserialize;

use crate::domain::usecases::profile::{
    account::UpdateAccount, email_verify::VerifyEmail, password::ChangePasswordInput,
};

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
/// Fields left `null` or absent are unchanged.
///
/// An empty string clears a contact field: JSON has one `null` and the query one
/// `NULL`, but "absent" and "emptied" are different requests and need different
/// signals.
///
/// `avatar_path` is deliberately absent. The object key belongs to the avatar
/// endpoints, so a client cannot point its account at an object it does not own.
pub struct UpdateAccountRequest {
    pub name: Option<String>,
    pub bio: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

impl From<UpdateAccountRequest> for UpdateAccount {
    fn from(value: UpdateAccountRequest) -> Self {
        Self {
            name: value.name,
            bio: value.bio,
            username: value.username,
            email: value.email,
            phone: value.phone,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

impl From<ChangePasswordRequest> for ChangePasswordInput {
    fn from(value: ChangePasswordRequest) -> Self {
        Self {
            current_password: value.current_password,
            new_password: value.new_password,
        }
    }
}

/// The multipart body accepted by the avatar upload.
///
/// The handler reads the part directly; this schema exists only for the document.
#[derive(utoipa::ToSchema)]
pub struct AvatarUploadRequest {
    /// JPEG or PNG, decoded at most 5 MiB.
    #[schema(value_type = String, format = Binary)]
    pub avatar: String,
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyEmailRequest {
    pub session_id: String,
    pub otp: String,
}

impl From<VerifyEmailRequest> for VerifyEmail {
    fn from(value: VerifyEmailRequest) -> Self {
        Self {
            session_id: value.session_id,
            otp: value.otp,
        }
    }
}
