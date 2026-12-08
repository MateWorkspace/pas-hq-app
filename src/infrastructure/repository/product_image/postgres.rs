use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{
    domain::{
        contracts::{
            repository::{
                RepositoryFuture,
                product_image::{CreateImageArgs, ProductImageRepository},
            },
            utility::{DbExecutor, Logger},
        },
        models::{AppContext, RepositoryError, entity::ProductImage},
    },
    infrastructure::utility::transactor::PoolExecutor,
};

use super::{
    super::shared::{
        error::{OperationError, finish},
        query::count_total,
        scan,
    },
    postgres_query as query,
};

pub struct PostgresProductImage {
    database: PgPool,
    logger: Arc<dyn Logger>,
}

impl PostgresProductImage {
    pub fn new(database: PgPool, logger: Arc<dyn Logger>) -> Self {
        Self { database, logger }
    }
}

impl ProductImageRepository for PostgresProductImage {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateImageArgs,
    ) -> RepositoryFuture<'a, ProductImage> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<ProductImage, OperationError> = async {
                let mut query = query::create(&input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::product_image::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/create",
                result,
                || RepositoryError::ProductNotFound,
            )
        })
    }

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<ProductImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<ProductImage>, OperationError> = async {
                let mut query = query::find_by_id(id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::product_image::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/find_by_id",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }

    fn list_by_product<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Vec<ProductImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<ProductImage>, OperationError> = async {
                let mut query = query::list_by_product(product_id);
                let rows = executor.fetch_all(query.build()).await?;
                let mut items = Vec::with_capacity(rows.len());
                for row in &rows {
                    items.push(scan::product_image::decode(row)?);
                }
                Ok(items)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/list_by_product",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }

    fn count_by_product<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, u64> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<u64, OperationError> = async {
                let mut counting = query::count_by_product(product_id);
                let row = executor.fetch_one(counting.build()).await?;
                Ok(count_total(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/count",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }

    fn find_cover<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Option<ProductImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<ProductImage>, OperationError> = async {
                let mut query = query::find_cover(product_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::product_image::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/find_cover",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }

    fn list_object_keys<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<String>, OperationError> = async {
                let mut query = query::list_object_keys(product_id);
                let rows = executor.fetch_all(query.build()).await?;
                Ok(rows
                    .iter()
                    .filter_map(|row| row.try_get::<String, _>("object_key").ok())
                    .collect())
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/list_object_keys",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }

    fn update_alt_text<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
        alt_text: String,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, ProductImage> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<ProductImage, OperationError> = async {
                let mut query = query::update_alt_text(id, alt_text, updated_by);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::product_image::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/update_alt_text",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }

    fn reorder<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
        ordered_ids: Vec<i64>,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, Vec<ProductImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<ProductImage>, OperationError> = async {
                // Reject a list that is not this product's gallery exactly: a partial
                // list would leave unnamed rows at their old positions and collide.
                let mut ids_query = query::list_ids(product_id);
                let rows = executor.fetch_all(ids_query.build()).await?;
                let mut existing: Vec<i64> = rows
                    .iter()
                    .filter_map(|row| row.try_get::<i64, _>("id").ok())
                    .collect();
                let mut requested = ordered_ids.clone();
                existing.sort_unstable();
                requested.sort_unstable();
                if existing != requested {
                    return Err(OperationError::Domain(
                        RepositoryError::ProductImageOrderInvalid,
                    ));
                }

                let mut query = query::reorder(product_id, &ordered_ids, updated_by);
                let rows = executor.fetch_all(query.build()).await?;
                let mut items = Vec::with_capacity(rows.len());
                for row in &rows {
                    items.push(scan::product_image::decode(row)?);
                }
                items.sort_by_key(|image| image.position);
                Ok(items)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/reorder",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }

    fn delete<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, String> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<String, OperationError> = async {
                let mut delete = query::delete(id);
                let row = executor.fetch_one(delete.build()).await?;
                let object_key = row.try_get::<String, _>("object_key")?;
                // The caller reorders the gallery afterwards, which closes the gap and
                // keeps position 0 as the cover. Closing it here would need the
                // product id, which this row no longer carries.
                Ok(object_key)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_image/delete",
                result,
                || RepositoryError::ProductImageNotFound,
            )
        })
    }
}
