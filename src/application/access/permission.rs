use std::{collections::HashMap, sync::Arc};

use crate::{
    application::shared::permissions::{PERMISSION_GROUPS, PERMISSION_LIST},
    domain::{
        contracts::{
            repository::{
                Pagination,
                permission::{ListArgs, PermissionRepository},
            },
            utility::Logger,
        },
        models::{AppContext, RepositoryError, UsecaseError, entity::Permission, logger::Meta},
        usecases::{
            PageSlice, UsecaseFuture,
            access::permission::{
                GroupedPermission, ListPermissions, ManagePermission, PermissionGroup,
            },
            shared::PermissionGuard,
        },
    },
};

pub struct PermissionManagement {
    permissions: Arc<dyn PermissionRepository>,
    permission_guard: Arc<dyn PermissionGuard>,
    logger: Arc<dyn Logger>,
}

impl PermissionManagement {
    pub fn new(
        permissions: Arc<dyn PermissionRepository>,
        permission_guard: Arc<dyn PermissionGuard>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            permissions,
            permission_guard,
            logger,
        }
    }

    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }
}

impl ManagePermission for PermissionManagement {
    fn list_permissions<'a>(
        &'a self,
        context: &'a AppContext,
        request: ListPermissions,
    ) -> UsecaseFuture<'a, PageSlice<Permission>> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PERMISSION_LIST])
                .await?;

            self.permissions
                .list(
                    context,
                    None,
                    ListArgs {
                        name_contains: request.name_contains,
                        pagination: Pagination {
                            limit: request.page.limit,
                            offset: request.page.offset,
                        },
                    },
                )
                .await
                .map_err(|error| {
                    self.log_repository_error(
                        context,
                        "application/access/permission/list",
                        &error,
                    );
                    UsecaseError::Repository(error)
                })
        })
    }

    fn list_grouped_permissions<'a>(
        &'a self,
        context: &'a AppContext,
    ) -> UsecaseFuture<'a, Vec<PermissionGroup>> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PERMISSION_LIST])
                .await?;

            let slugs = PERMISSION_GROUPS
                .iter()
                .flat_map(|(_, _, group)| group.iter().map(|&slug| slug.to_owned()))
                .collect();
            let permissions = self
                .permissions
                .list_by_slugs(context, None, slugs)
                .await
                .map_err(|error| {
                    self.log_repository_error(
                        context,
                        "application/access/permission/list_grouped",
                        &error,
                    );
                    UsecaseError::Repository(error)
                })?;

            Ok(registered_permission_groups(permissions))
        })
    }
}

fn registered_permission_groups(permissions: Vec<Permission>) -> Vec<PermissionGroup> {
    let mut permissions: HashMap<_, _> = permissions
        .into_iter()
        .map(|permission| (permission.slug.clone(), permission))
        .collect();

    PERMISSION_GROUPS
        .iter()
        .filter_map(|&(resource, label, slugs)| {
            let permissions: Vec<_> = slugs
                .iter()
                .filter_map(|&slug| {
                    let permission = permissions.remove(slug)?;
                    let action = slug.strip_prefix(resource)?.strip_prefix(':')?;
                    Some(GroupedPermission {
                        permission,
                        action: action.to_owned(),
                    })
                })
                .collect();

            if permissions.is_empty() {
                return None;
            }

            Some(PermissionGroup {
                resource: resource.to_owned(),
                label: label.to_owned(),
                permissions,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn permission(id: i64, slug: &str) -> Permission {
        Permission {
            id,
            slug: slug.to_owned(),
            name: slug.to_owned(),
            description: String::new(),
            created_at: chrono::DateTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn catalog_uses_compiled_membership_and_order_with_database_ids() {
        let groups = registered_permission_groups(vec![
            permission(1, "user:runtime_action"),
            permission(2, "role:update"),
            permission(3, "user:reset_password"),
            permission(4, "user:list"),
            permission(5, "permission:create"),
        ]);

        let resources: Vec<_> = groups.iter().map(|group| group.resource.as_str()).collect();
        assert_eq!(resources, ["user", "role"]);
        let user_actions: Vec<_> = groups[0]
            .permissions
            .iter()
            .map(|entry| (entry.action.as_str(), entry.permission.id))
            .collect();
        assert_eq!(user_actions, [("list", 4), ("reset_password", 3)]);
        assert_eq!(groups[1].permissions[0].permission.id, 2);
    }

    #[test]
    fn each_compiled_group_has_unique_slugs_for_its_resource() {
        let mut slugs = std::collections::HashSet::new();
        for &(resource, _, group) in PERMISSION_GROUPS {
            for &slug in group {
                assert_eq!(
                    slug.split_once(':').map(|(prefix, _)| prefix),
                    Some(resource)
                );
                assert!(slugs.insert(slug), "duplicate permission slug {slug}");
            }
        }
    }
}
