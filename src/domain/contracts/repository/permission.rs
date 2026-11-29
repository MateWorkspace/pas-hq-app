use crate::domain::{
    contracts::utility::DbExecutor,
    models::{AppContext, entity::Permission},
};

use super::{Pagination, RepositoryFuture};
use crate::domain::usecases::PageSlice;

/// Persistence for authorization actions.
///
/// The slug is unique and stays stable for role grants.
pub trait PermissionRepository: Send + Sync {
    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<Permission>>;

    fn find_by_slug<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        slug: &'a str,
    ) -> RepositoryFuture<'a, Option<Permission>>;

    fn list<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        filter: ListArgs,
    ) -> RepositoryFuture<'a, PageSlice<Permission>>;

    fn list_by_slugs<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        slugs: Vec<String>,
    ) -> RepositoryFuture<'a, Vec<Permission>>;
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ListArgs {
    pub name_contains: Option<String>,
    pub pagination: Pagination,
}
