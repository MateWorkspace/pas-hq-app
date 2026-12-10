use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};

use crate::{
    domain::{
        contracts::{
            repository::{
                RepositoryFuture,
                password_reset::{CreateArgs, PasswordResetRepository},
            },
            utility::{DbExecutor, Logger},
        },
        models::{AppContext, RepositoryError, entity::PasswordReset},
    },
    infrastructure::utility::transactor::PoolExecutor,
};

use super::{
    super::shared::{
        error::{OperationError, finish},
        scan,
    },
    postgres_query as query,
};

pub struct PostgresPasswordReset {
    database: PgPool,
    logger: Arc<dyn Logger>,
}

impl PostgresPasswordReset {
    pub fn new(database: PgPool, logger: Arc<dyn Logger>) -> Self {
        Self { database, logger }
    }
}

impl PasswordResetRepository for PostgresPasswordReset {
    fn upsert<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, PasswordReset> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<PasswordReset, OperationError> = async {
                let mut query = query::upsert(&input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::password_reset::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/upsert",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }

    fn find_by_session<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, Option<PasswordReset>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<PasswordReset>, OperationError> = async {
                let mut query = query::find_by_session(session_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::password_reset::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/find_by_session",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }

    fn find_by_user<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<PasswordReset>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<PasswordReset>, OperationError> = async {
                let mut query = query::find_by_user(user_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::password_reset::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/find_by_user",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }

    fn record_failure<'a>(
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
                let mut query = query::record_failure(id);
                let row = executor.fetch_one(query.build()).await?;
                Ok(row.try_get("attempts")?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/record_failure",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }

    fn mark_verified<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        expires_at: DateTime<Utc>,
        verified_at: DateTime<Utc>,
    ) -> RepositoryFuture<'a, PasswordReset> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<PasswordReset, OperationError> = async {
                let mut query = query::mark_verified(id, expires_at, verified_at);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::password_reset::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/mark_verified",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }

    fn delete_by_session<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, ()> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<(), OperationError> = async {
                let mut query = query::delete_by_session(session_id);
                executor.execute(query.build()).await?;
                Ok(())
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/delete_by_session",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }

    fn delete_by_user<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
    ) -> RepositoryFuture<'a, ()> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<(), OperationError> = async {
                let mut query = query::delete_by_user(user_id);
                executor.execute(query.build()).await?;
                Ok(())
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/delete_by_user",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }

    fn complete<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
        password_hash: &'a str,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, ()> {
        Box::pin(async move {
            let result: Result<(), OperationError> = async {
                if let Some(executor) = executor {
                    executor
                        .execute(
                            sqlx::query(
                                "UPDATE base_auths SET password_hash = $1, updated_at = NOW() WHERE user_id = $2",
                            )
                            .bind(password_hash)
                            .bind(user_id),
                        )
                        .await?;
                    executor
                        .execute(
                            sqlx::query("DELETE FROM password_resets WHERE session_id = $1")
                                .bind(session_id),
                        )
                        .await?;
                } else {
                    let mut transaction = self.database.begin().await?;
                    sqlx::query(
                        "UPDATE base_auths SET password_hash = $1, updated_at = NOW() WHERE user_id = $2",
                    )
                    .bind(password_hash)
                    .bind(user_id)
                    .execute(&mut *transaction)
                    .await?;
                    sqlx::query("DELETE FROM password_resets WHERE session_id = $1")
                        .bind(session_id)
                        .execute(&mut *transaction)
                        .await?;
                    transaction.commit().await?;
                }
                Ok(())
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/password_reset/complete",
                result,
                || RepositoryError::PasswordResetNotFound,
            )
        })
    }
}
