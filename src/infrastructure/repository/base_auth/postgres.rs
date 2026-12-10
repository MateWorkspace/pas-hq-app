use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{
    domain::{
        contracts::{
            repository::{
                RepositoryFuture,
                base_auth::{BaseAuthRepository, CreateArgs, SetEmailOtpArgs, UpdateArgs},
            },
            utility::{DbExecutor, Logger},
        },
        models::{AppContext, RepositoryError, entity::BaseAuth},
    },
    infrastructure::utility::transactor::PoolExecutor,
};

use super::{
    super::shared::{
        error::{OperationError, finish, require_affected},
        scan,
    },
    postgres_query as query,
};

pub struct PostgresBaseAuth {
    database: PgPool,
    logger: Arc<dyn Logger>,
}

impl PostgresBaseAuth {
    pub fn new(database: PgPool, logger: Arc<dyn Logger>) -> Self {
        Self { database, logger }
    }
}

impl BaseAuthRepository for PostgresBaseAuth {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<BaseAuth, OperationError> = async {
                let mut query = query::create(&input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/create",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut query = query::find_by_id(id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_by_id",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_by_user_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut query = query::find_by_user_id(user_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_by_user_id",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_by_login<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut query = query::find_by_login(identifier);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_by_login",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_for_password_reset<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut query = query::find_for_password_reset(identifier);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_for_password_reset",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn update<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<BaseAuth, OperationError> = async {
                let mut query = query::update(id, &changes);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/update",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn set_email_otp<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        input: SetEmailOtpArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<BaseAuth, OperationError> = async {
                let mut query = query::set_email_otp(id, &input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/set_email_otp",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn record_email_otp_failure<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, i32> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<i32, OperationError> = async {
                let mut query = query::record_email_otp_failure(id);
                let row = executor.fetch_one(query.build()).await?;
                Ok(row.try_get("email_otp_attempts")?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/record_email_otp_failure",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn clear_email_otp<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<BaseAuth, OperationError> = async {
                let mut query = query::clear_email_otp(id, updated_by);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/clear_email_otp",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn mark_email_verified<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<BaseAuth, OperationError> = async {
                let mut query = query::mark_email_verified(id, updated_by);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/mark_email_verified",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn delete<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, ()> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<(), OperationError> = async {
                let mut query = query::delete(id);
                require_affected(
                    executor.execute(query.build()).await?.rows_affected(),
                    || RepositoryError::BaseAuthNotFound,
                )
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/delete",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }
}
