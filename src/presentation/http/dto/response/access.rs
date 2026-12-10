use serde::Serialize;

use crate::domain::{
    models::entity::{BaseAuth, Role, User},
    usecases::access::{permission::PermissionGroup, user::UserDetail},
};

use super::{model::AuditResponse, page::PageResponse};

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct RoleResponse {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub is_default: bool,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct RoleListResponse {
    pub data: Vec<RoleResponse>,
    pub page: PageResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PermissionSlugListResponse {
    pub data: Vec<String>,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PermissionResponse {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub created_at: String,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PermissionListResponse {
    pub data: Vec<PermissionResponse>,
    pub page: PageResponse,
}

#[derive(utoipa::ToSchema, Serialize)]
pub struct PermissionGroupListResponse {
    pub data: Vec<PermissionGroupResponse>,
}

#[derive(utoipa::ToSchema, Serialize)]
pub struct PermissionGroupResponse {
    pub resource: String,
    pub label: String,
    pub permissions: Vec<GroupedPermissionResponse>,
}

#[derive(utoipa::ToSchema, Serialize)]
pub struct GroupedPermissionResponse {
    #[serde(flatten)]
    pub permission: PermissionResponse,
    pub action: String,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub role_id: i64,
    pub name: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub is_active: bool,
    pub suspended_until: Option<String>,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct UserListResponse {
    pub data: Vec<UserResponse>,
    pub page: PageResponse,
}

/// One user and the credentials that let them sign in.
///
/// `credentials` is present separately rather than flattened onto the user, so the
/// split between an identity and its authentication record survives the wire: a
/// user without credentials is representable, and the client can say so.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct UserDetailResponse {
    #[serde(flatten)]
    pub user: UserResponse,
    pub credentials: Option<CredentialsResponse>,
}

/// The credential record, minus anything secret.
///
/// Written out field by field rather than deriving from `BaseAuth`: serializing
/// the entity would put `password_hash` in the response the moment someone added
/// `Serialize` to it. No query or login path may ever return the hash.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct CredentialsResponse {
    pub username: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub is_email_verified: bool,
    pub is_phone_verified: bool,
}

pub(crate) fn role(value: Role) -> RoleResponse {
    RoleResponse {
        id: value.id,
        slug: value.slug,
        name: value.name,
        description: value.description,
        is_default: value.is_default,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

pub(crate) fn permission(value: crate::domain::models::entity::Permission) -> PermissionResponse {
    PermissionResponse {
        id: value.id,
        slug: value.slug,
        name: value.name,
        description: value.description,
        created_at: value.created_at.to_rfc3339(),
    }
}

pub(crate) fn permission_group(group: PermissionGroup) -> PermissionGroupResponse {
    PermissionGroupResponse {
        resource: group.resource,
        label: group.label,
        permissions: group
            .permissions
            .into_iter()
            .map(|entry| GroupedPermissionResponse {
                permission: permission(entry.permission),
                action: entry.action,
            })
            .collect(),
    }
}

pub(crate) fn credentials(value: BaseAuth) -> CredentialsResponse {
    CredentialsResponse {
        username: value.username,
        email: value.email,
        phone: value.phone,
        is_email_verified: value.is_email_verified,
        is_phone_verified: value.is_phone_verified,
    }
}

pub fn user_detail(value: UserDetail) -> UserDetailResponse {
    UserDetailResponse {
        user: user(value.user),
        credentials: value.credentials.map(credentials),
    }
}

pub(crate) fn user(value: User) -> UserResponse {
    UserResponse {
        id: value.id,
        role_id: value.role_id,
        name: value.name,
        bio: value.bio,
        avatar_path: value.avatar_path,
        is_active: value.is_active,
        suspended_until: value.suspended_until.map(|at| at.to_rfc3339()),
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}
