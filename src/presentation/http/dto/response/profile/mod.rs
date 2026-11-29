use serde::Serialize;

use crate::domain::models::entity::{BaseAuth, User};

use super::model::AuditResponse;

/// The caller's own account.
///
/// Carries the credential record beside the identity, because the account page
/// shows the username and contact fields and should not need a second request for
/// them. `avatar_url` is presigned and short-lived; it is never stored.
#[derive(Clone, Debug, Serialize)]
pub struct AccountResponse {
    pub id: i64,
    pub role_id: i64,
    pub name: String,
    pub bio: String,
    pub is_active: bool,
    pub credentials: Option<AccountCredentialsResponse>,
    /// Short-lived URL for the current avatar, or `null` when there is none.
    pub avatar_url: Option<String>,
    pub audit: AuditResponse,
}

/// The credential record, minus anything secret.
///
/// Written field by field rather than derived from `BaseAuth`: that entity holds
/// `password_hash`, and deriving `Serialize` on it would put the hash on the wire.
#[derive(Clone, Debug, Serialize)]
pub struct AccountCredentialsResponse {
    pub username: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_email_verified: bool,
    pub is_phone_verified: bool,
}

pub(crate) fn account_credentials(value: BaseAuth) -> AccountCredentialsResponse {
    AccountCredentialsResponse {
        username: value.username,
        email: value.email,
        phone: value.phone,
        is_email_verified: value.is_email_verified,
        is_phone_verified: value.is_phone_verified,
    }
}

pub(crate) fn account(
    value: User,
    credentials: Option<BaseAuth>,
    avatar_url: Option<String>,
) -> AccountResponse {
    AccountResponse {
        id: value.id,
        role_id: value.role_id,
        name: value.name,
        bio: value.bio,
        is_active: value.is_active,
        credentials: credentials.map(account_credentials),
        avatar_url,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct AvatarResponse {
    /// Presigned, short-lived, and regenerated on every upload.
    pub url: String,
}
