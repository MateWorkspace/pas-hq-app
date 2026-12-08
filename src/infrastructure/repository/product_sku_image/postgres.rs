use std::sync::Arc;

use sqlx::{PgPool, Row};

use crate::{
    domain::{
        contracts::{
            repository::{
                RepositoryFuture, SkuImageKey,
                product_sku_image::{CreateImageArgs, ProductSkuImageRepository},
            },
            utility::{DbExecutor, Logger},
        },
        models::{AppContext, RepositoryError, entity::ProductSkuImage},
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

pub struct PostgresProductSkuImage {
    database: PgPool,
    logger: Arc<dyn Logger>,
}

impl PostgresProductSkuImage {
    pub fn new(database: PgPool, logger: Arc<dyn Logger>) -> Self {
        Self { database, logger }
    }
}

impl ProductSkuImageRepository for PostgresProductSkuImage {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        input: CreateImageArgs,
    ) -> RepositoryFuture<'a, ProductSkuImage> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<ProductSkuImage, OperationError> = async {
                let mut query = query::create(&input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::product_sku_image::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/create",
                result,
                || RepositoryError::ProductSkuNotFound,
            )
        })
    }

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<ProductSkuImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<ProductSkuImage>, OperationError> = async {
                let mut query = query::find_by_id(id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::product_sku_image::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/find_by_id",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }

    fn list_by_sku<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, Vec<ProductSkuImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<ProductSkuImage>, OperationError> = async {
                let mut query = query::list_by_sku(sku_id);
                let rows = executor.fetch_all(query.build()).await?;
                let mut items = Vec::with_capacity(rows.len());
                for row in &rows {
                    items.push(scan::product_sku_image::decode(row)?);
                }
                Ok(items)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/list_by_sku",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }

    fn count_by_sku<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, u64> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<u64, OperationError> = async {
                let mut counting = query::count_by_sku(sku_id);
                let row = executor.fetch_one(counting.build()).await?;
                Ok(count_total(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/count",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }

    fn find_thumbnail<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, Option<ProductSkuImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Option<ProductSkuImage>, OperationError> = async {
                let mut query = query::find_thumbnail(sku_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::product_sku_image::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/find_thumbnail",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }

    fn list_object_keys<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<String>, OperationError> = async {
                let mut query = query::list_object_keys(sku_id);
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
                "repository/product_sku_image/list_object_keys",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }

    fn list_object_keys_for_product<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        product_id: i64,
    ) -> RepositoryFuture<'a, Vec<SkuImageKey>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<SkuImageKey>, OperationError> = async {
                let mut query = query::list_keys_for_product(product_id);
                let rows = executor.fetch_all(query.build()).await?;
                Ok(rows
                    .iter()
                    .filter_map(|row| {
                        Some(SkuImageKey {
                            sku_id: row.try_get("sku_id").ok()?,
                            object_key: row.try_get("object_key").ok()?,
                        })
                    })
                    .collect())
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/list_object_keys_for_product",
                result,
                || RepositoryError::ProductSkuImageNotFound,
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
    ) -> RepositoryFuture<'a, ProductSkuImage> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<ProductSkuImage, OperationError> = async {
                let mut query = query::update_alt_text(id, alt_text, updated_by);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::product_sku_image::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/update_alt_text",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }

    fn reorder<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_id: i64,
        ordered_ids: Vec<i64>,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, Vec<ProductSkuImage>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<ProductSkuImage>, OperationError> = async {
                let mut ids_query = query::list_ids(sku_id);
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

                let mut query = query::reorder(sku_id, &ordered_ids, updated_by);
                let rows = executor.fetch_all(query.build()).await?;
                let mut items = Vec::with_capacity(rows.len());
                for row in &rows {
                    items.push(scan::product_sku_image::decode(row)?);
                }
                items.sort_by_key(|image| image.position);
                Ok(items)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/reorder",
                result,
                || RepositoryError::ProductSkuImageNotFound,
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
                Ok(object_key)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/product_sku_image/delete",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }

    fn list_object_keys_of_skus<'a>(
        &'a self,
        context: &'a AppContext,
        executor: Option<&'a mut dyn DbExecutor>,
        sku_ids: Vec<i64>,
    ) -> RepositoryFuture<'a, Vec<String>> {
        Box::pin(async move {
            let mut pool_executor = PoolExecutor::new(self.database.clone());
            let executor = match executor {
                Some(executor) => &mut *executor,
                None => &mut pool_executor,
            };
            let result: Result<Vec<String>, OperationError> = async {
                if sku_ids.is_empty() {
                    return Ok(Vec::new());
                }
                let mut query = query::list_keys_of_skus(&sku_ids);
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
                "repository/product_sku_image/list_object_keys_of_skus",
                result,
                || RepositoryError::ProductSkuImageNotFound,
            )
        })
    }
}
