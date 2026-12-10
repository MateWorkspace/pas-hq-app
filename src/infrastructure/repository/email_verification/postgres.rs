use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{
    domain::{
        contracts::{
            repository::{
                RepositoryFuture,
                email_verification::{CreateArgs, EmailVerificationRepository},
            },
            utility::{DbExecutor, Logger},
        },
        models::{AppContext, RepositoryError, entity::EmailVerification},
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

pub struct PostgresEmailVerification {
    database: PgPool,
    logger: Arc<dyn Logger>,
}

impl PostgresEmailVerification {
    pub fn new(database: PgPool, logger: Arc<dyn Logger>) -> Self {
        Self { database, logger }
    }
}

impl EmailVerificationRepository for PostgresEmailVerification {
    fn upsert<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, EmailVerification> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<EmailVerification, OperationError> = async {
                let mut query = query::upsert(&input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::email_verification::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/email_verification/upsert",
                result,
                || RepositoryError::EmailVerificationNotFound,
            )
        })
    }

    fn find_by_session<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, Option<EmailVerification>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<EmailVerification>, OperationError> = async {
                let mut query = query::find_by_session(session_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::email_verification::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/email_verification/find_by_session",
                result,
                || RepositoryError::EmailVerificationNotFound,
            )
        })
    }

    fn find_by_user<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<EmailVerification>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<EmailVerification>, OperationError> = async {
                let mut query = query::find_by_user(user_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::email_verification::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/email_verification/find_by_user",
                result,
                || RepositoryError::EmailVerificationNotFound,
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
                "repository/email_verification/record_failure",
                result,
                || RepositoryError::EmailVerificationNotFound,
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
                "repository/email_verification/delete_by_session",
                result,
                || RepositoryError::EmailVerificationNotFound,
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
                "repository/email_verification/delete_by_user",
                result,
                || RepositoryError::EmailVerificationNotFound,
            )
        })
    }
}
