use serde::Deserialize;

use crate::domain::usecases::access::{
    permission::ListPermissions,
    user::{CreateUser, ListUsers, UpdateUser},
};

/// List filter with paging.
///
/// Paging is declared here instead of flattened from `PageQuery`: the query
/// extractor uses `serde_urlencoded`, which cannot deserialize `flatten`.
#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Debug, Deserialize)]
#[into_params(parameter_in = Query)]
pub struct ListPermissionsQuery {
    pub name_contains: Option<String>,
    #[serde(default = "crate::presentation::http::dto::request::page::default_limit")]
    #[param(required = false, default = 10)]
    pub limit: u32,
    #[serde(default)]
    #[param(required = false, default = 0)]
    pub offset: u32,
}

impl ListPermissionsQuery {
    pub(crate) fn into_list(self) -> ListPermissions {
        ListPermissions {
            name_contains: self.name_contains,
            page: crate::presentation::http::dto::request::page::page_from(self.limit, self.offset),
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateUserRequest {
    pub role_id: i64,
    pub name: String,
    #[serde(default)]
    pub bio: String,
    pub avatar_path: Option<String>,
    #[serde(default = "default_active")]
    pub is_active: bool,
    pub username: String,
    pub password: String,
    pub email: Option<String>,
    pub phone: Option<String>,
}

impl From<CreateUserRequest> for CreateUser {
    fn from(value: CreateUserRequest) -> Self {
        Self {
            role_id: value.role_id,
            name: value.name,
            bio: value.bio,
            avatar_path: value.avatar_path,
            is_active: value.is_active,
            username: value.username,
            password: value.password,
            email: value.email,
            phone: value.phone,
        }
    }
}

const fn default_active() -> bool {
    true
}

#[derive(utoipa::ToSchema, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResetPasswordRequest {
    pub new_password: String,
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateUserRequest {
    pub role_id: Option<i64>,
    pub name: Option<String>,
    pub bio: Option<String>,
    pub avatar_path: Option<String>,
    /// Removes the avatar. An absent `avatar_path` means unchanged, so this
    /// flag is what makes "no avatar" requestable.
    #[serde(default)]
    pub clear_avatar_path: bool,
    pub is_active: Option<bool>,
    /// RFC 3339 timestamp, or `null`.
    pub suspended_until: Option<String>,
    #[serde(default)]
    pub clear_suspended_until: bool,
}

impl UpdateUserRequest {
    pub(crate) fn into_update(self, id: i64) -> Result<UpdateUser, String> {
        let suspended_until = match self.suspended_until {
            Some(value) => Some(
                chrono::DateTime::parse_from_rfc3339(&value)
                    .map_err(|_| "suspended_until must be an RFC 3339 timestamp".to_owned())?
                    .with_timezone(&chrono::Utc),
            ),
            None => None,
        };

        Ok(UpdateUser {
            id,
            role_id: self.role_id,
            name: self.name,
            bio: self.bio,
            avatar_path: self.avatar_path,
            clear_avatar_path: self.clear_avatar_path,
            is_active: self.is_active,
            suspended_until,
            clear_suspended_until: self.clear_suspended_until,
        })
    }
}

/// List filter with paging.
///
/// Paging is declared here instead of flattened from `PageQuery`: the query
/// extractor uses `serde_urlencoded`, which cannot deserialize `flatten`.
#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Debug, Deserialize)]
#[into_params(parameter_in = Query)]
pub struct ListUsersQuery {
    pub role_id: Option<i64>,
    pub is_active: Option<bool>,
    pub name_contains: Option<String>,
    #[serde(default = "crate::presentation::http::dto::request::page::default_limit")]
    #[param(required = false, default = 10)]
    pub limit: u32,
    #[serde(default)]
    #[param(required = false, default = 0)]
    pub offset: u32,
}

impl ListUsersQuery {
    pub(crate) fn into_list(self) -> ListUsers {
        ListUsers {
            role_id: self.role_id,
            is_active: self.is_active,
            name_contains: self.name_contains,
            page: crate::presentation::http::dto::request::page::page_from(self.limit, self.offset),
        }
    }
}
