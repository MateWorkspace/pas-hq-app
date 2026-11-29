use crate::domain::models::{AppContext, entity::Permission};

use super::super::{Page, PageSlice, UsecaseFuture};

/// Administrative operations for authorization actions.
///
/// Permission definitions are provisioned by seeds. The API exposes catalog reads.
pub trait ManagePermission: Send + Sync {
    fn list_permissions<'a>(
        &'a self,
        context: &'a AppContext,
        request: ListPermissions,
    ) -> UsecaseFuture<'a, PageSlice<Permission>>;

    fn list_grouped_permissions<'a>(
        &'a self,
        context: &'a AppContext,
    ) -> UsecaseFuture<'a, Vec<PermissionGroup>>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PermissionGroup {
    pub resource: String,
    pub label: String,
    pub permissions: Vec<GroupedPermission>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupedPermission {
    pub permission: Permission,
    pub action: String,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ListPermissions {
    pub name_contains: Option<String>,
    pub page: Page,
}
