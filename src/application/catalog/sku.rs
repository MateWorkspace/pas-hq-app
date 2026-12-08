use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use crate::{
    application::shared::permissions::{SKU_DELETE, SKU_LIST, SKU_REGENERATE, SKU_UPDATE},
    domain::{
        contracts::{
            repository::{
                Pagination,
                inventory::InventoryRepository,
                product::ProductRepository,
                product_sku::{CreateArgs, ProductSkuRepository},
                product_sku_image::ProductSkuImageRepository,
                product_variant::ProductVariantRepository,
                product_variant_selection::ProductVariantSelectionRepository,
            },
            storage::{ObjectScope, ObjectStorage},
            utility::Logger,
            validator::ProductValidator,
        },
        models::{AppContext, RepositoryError, UsecaseError, entity::ProductSku, logger::Meta},
        usecases::{
            UsecaseFuture,
            catalog::sku::{
                ManageSku, RegenerateProductSkus, RegenerateProductSkusInput, RemovedSku,
                SetSkuCode, SkuRegenerationPlan, UpdateSku,
            },
            shared::PermissionGuard,
        },
    },
};

type Combination = (String, Vec<i64>);

/// Generated SKUs, including the reconcile operation that keeps them valid.
use crate::{
    domain::contracts::utility::Transactor, infrastructure::utility::transactor::PgTransactor,
};

pub struct SkuManagement {
    products: Arc<dyn ProductRepository>,
    validator: Arc<dyn ProductValidator>,
    skus: Arc<dyn ProductSkuRepository>,
    sku_images: Arc<dyn ProductSkuImageRepository>,
    storage: Arc<dyn ObjectStorage>,
    variants: Arc<dyn ProductVariantRepository>,
    selections: Arc<dyn ProductVariantSelectionRepository>,
    inventories: Arc<dyn InventoryRepository>,
    transactor: Arc<PgTransactor>,
    permission_guard: Arc<dyn PermissionGuard>,
    logger: Arc<dyn Logger>,
}

impl SkuManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        products: Arc<dyn ProductRepository>,
        validator: Arc<dyn ProductValidator>,
        skus: Arc<dyn ProductSkuRepository>,
        sku_images: Arc<dyn ProductSkuImageRepository>,
        storage: Arc<dyn ObjectStorage>,
        variants: Arc<dyn ProductVariantRepository>,
        selections: Arc<dyn ProductVariantSelectionRepository>,
        inventories: Arc<dyn InventoryRepository>,
        transactor: Arc<PgTransactor>,
        permission_guard: Arc<dyn PermissionGuard>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            products,
            validator,
            skus,
            sku_images,
            storage,
            variants,
            selections,
            inventories,
            transactor,
            permission_guard,
            logger,
        }
    }

    fn log_usecase_error(&self, context: &AppContext, tag: &str, error: &UsecaseError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    /// One line for a rejected field, carrying only the stable code.
    fn log_validation_error(
        &self,
        context: &AppContext,
        tag: &str,
        error: &crate::domain::models::ValidatorError,
    ) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }
    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    /// The product's code prefix and the highest suffix already in use.
    ///
    /// Read once, before the transaction deletes anything, so numbering continues
    /// past the live SKUs instead of colliding with a retained code. A product
    /// code is unique, so `{code}-NN` cannot collide across products either.
    async fn code_seed(
        &self,
        context: &AppContext,
        product_id: i64,
        tag: &str,
    ) -> Result<(String, u32), UsecaseError> {
        let product = self
            .products
            .find_by_id(context, None, product_id)
            .await
            .map_err(|error| {
                self.log_repository_error(context, tag, &error);
                UsecaseError::Repository(error)
            })?
            .ok_or(UsecaseError::Repository(RepositoryError::ProductNotFound))?;

        let prefix = product.code.unwrap_or_else(|| format!("P{product_id}"));

        let existing = self
            .skus
            .list_by_product(context, None, product_id)
            .await
            .map_err(|error| {
                self.log_repository_error(context, tag, &error);
                UsecaseError::Repository(error)
            })?;

        let used = existing
            .iter()
            .map(|sku| sku.code.as_str())
            .filter_map(|code| code.rsplit_once('-').map(|(_, suffix)| suffix))
            .filter_map(|suffix| suffix.parse::<u32>().ok())
            .max()
            .unwrap_or(0);

        Ok((prefix, used))
    }

    /// Build the cartesian product of one selection per variant.
    ///
    /// A product with no variants yields one empty combination, which is the key of
    /// a variant-less SKU. A variant with no selections yields no combination at
    /// all, because its design is still incomplete.
    async fn valid_combinations(
        &self,
        context: &AppContext,
        product_id: i64,
        tag: &str,
    ) -> Result<Vec<Combination>, UsecaseError> {
        let variants = self
            .variants
            .list_by_product(context, None, product_id)
            .await
            .map_err(|error| {
                self.log_repository_error(context, tag, &error);
                UsecaseError::Repository(error)
            })?;

        if variants.is_empty() {
            return Ok(vec![(String::new(), Vec::new())]);
        }

        let mut combinations: Vec<Vec<i64>> = vec![Vec::new()];
        for variant in &variants {
            let selections = self
                .selections
                .list_by_variant(context, None, variant.id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            if selections.is_empty() {
                self.logger.warn(
                    context,
                    tag,
                    "variant has no selections, so no SKUs can be generated yet",
                    Some(&Meta::from([("variant_id".into(), variant.id.into())])),
                );
                return Ok(Vec::new());
            }

            let mut next = Vec::with_capacity(combinations.len() * selections.len());
            for prefix in &combinations {
                for selection in &selections {
                    let mut extended = prefix.clone();
                    extended.push(selection.id);
                    next.push(extended);
                }
            }
            combinations = next;
        }

        let mut keys = Vec::with_capacity(combinations.len());
        for mut selection_ids in combinations {
            selection_ids.sort_unstable();
            let key = selection_ids
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("-");
            keys.push((key, selection_ids));
        }

        Ok(keys)
    }
}

impl ManageSku for SkuManagement {
    fn list_skus<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
    ) -> UsecaseFuture<'a, Vec<ProductSku>> {
        Box::pin(async move {
            self.permission_guard.require(context, &[SKU_LIST]).await?;

            self.skus
                .list_by_product(context, None, product_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, "application/catalog/sku/list", &error);
                    UsecaseError::Repository(error)
                })
        })
    }

    fn set_sku_code<'a>(
        &'a self,
        context: &'a AppContext,
        input: SetSkuCode,
    ) -> UsecaseFuture<'a, ProductSku> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_UPDATE])
                .await?;

            match self
                .skus
                .update_code(context, None, input.sku_id, input.code, context.actor_id())
                .await
            {
                Ok(sku) => {
                    let meta = Meta::from([("sku_id".into(), sku.id.into())]);
                    self.logger.info(
                        context,
                        "application/catalog/sku/set_code",
                        "SKU code updated",
                        Some(&meta),
                    );
                    Ok(sku)
                }
                Err(error) => {
                    self.log_repository_error(context, "application/catalog/sku/set_code", &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn update_sku<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateSku,
    ) -> UsecaseFuture<'a, ProductSku> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_UPDATE])
                .await?;

            let tag = "application/catalog/sku/update";

            /*
             * Code: absent leaves it, a value sets it, and a request to blank it is
             * refused because the column is required and generated.
             */
            let code = match input.code {
                None => None,
                Some(Some(value)) if value.trim().is_empty() => {
                    let error = crate::domain::models::ValidatorError::ProductCodeRequired;
                    self.log_validation_error(context, tag, &error);
                    return Err(UsecaseError::Validation(error));
                }
                Some(Some(value)) => Some(value.trim().to_owned()),
                Some(None) => {
                    let error = crate::domain::models::ValidatorError::ProductCodeRequired;
                    self.log_validation_error(context, tag, &error);
                    return Err(UsecaseError::Validation(error));
                }
            };

            /*
             * Barcode: absent leaves it, a value sets it, `null` or a blank string
             * clears it. A printed barcode is checked by the same rule the product
             * barcode used before it moved here.
             */
            let barcode = match input.barcode {
                None => None,
                Some(None) => Some(None),
                Some(Some(value)) => {
                    let trimmed = value.trim();
                    if trimmed.is_empty() {
                        Some(None)
                    } else {
                        if let Err(error) = self.validator.barcode(context, trimmed) {
                            self.log_validation_error(context, tag, &error);
                            return Err(UsecaseError::Validation(error));
                        }
                        Some(Some(trimmed.to_owned()))
                    }
                }
            };

            match self
                .skus
                .update_details(
                    context,
                    None,
                    input.sku_id,
                    code,
                    barcode,
                    input.is_active,
                    context.actor_id(),
                )
                .await
            {
                Ok(sku) => {
                    let meta = Meta::from([
                        ("sku_id".into(), sku.id.into()),
                        ("is_active".into(), sku.is_active.into()),
                    ]);
                    self.logger
                        .info(context, tag, "SKU details updated", Some(&meta));
                    Ok(sku)
                }
                Err(error) => {
                    self.log_repository_error(context, tag, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn delete_sku<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_DELETE])
                .await?;

            let tag = "application/catalog/sku/delete";

            // The image rows cascade from the SKU, so their keys must be read first;
            // otherwise the objects stay in the bucket with nothing naming them.
            let keys = self
                .sku_images
                .list_object_keys(context, None, id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            match self.skus.delete(context, None, id).await {
                Ok(()) => {
                    for key in &keys {
                        if let Err(error) = self
                            .storage
                            .remove(context, ObjectScope::ProductImage, key)
                            .await
                        {
                            self.logger.warn(
                                context,
                                tag,
                                "a SKU image object could not be removed after delete",
                                Some(&Meta::from([("error_code".into(), error.code().into())])),
                            );
                        }
                    }

                    let meta = Meta::from([
                        ("sku_id".into(), id.into()),
                        ("image_count".into(), (keys.len() as u64).into()),
                    ]);
                    self.logger.warn(
                        context,
                        tag,
                        "SKU deleted; its prices, stock, and images were cascaded",
                        Some(&meta),
                    );
                    Ok(())
                }
                Err(error) => {
                    self.log_repository_error(context, "application/catalog/sku/delete", &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }
}

impl RegenerateProductSkus for SkuManagement {
    fn regenerate_product_skus<'a>(
        &'a self,
        context: &'a AppContext,
        input: RegenerateProductSkusInput,
    ) -> UsecaseFuture<'a, SkuRegenerationPlan> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_REGENERATE])
                .await?;

            let tag = "application/catalog/sku/regenerate";

            let combinations = self
                .valid_combinations(context, input.product_id, tag)
                .await?;
            let desired: BTreeMap<String, Vec<i64>> = combinations.into_iter().collect();

            let existing = self
                .skus
                .list_by_product(context, None, input.product_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;
            let existing_by_key: BTreeMap<String, ProductSku> = existing
                .into_iter()
                .map(|sku| (sku.selection_key.clone(), sku))
                .collect();

            let mut created_keys = Vec::new();
            for key in desired.keys() {
                if !existing_by_key.contains_key(key) {
                    created_keys.push(key.clone());
                }
            }

            let mut retained_keys = Vec::new();
            let mut removed_skus = Vec::new();
            for (key, sku) in &existing_by_key {
                if desired.contains_key(key) {
                    retained_keys.push(key.clone());
                    continue;
                }

                let holdings = self
                    .inventories
                    .list_by_sku(
                        context,
                        None,
                        sku.id,
                        Pagination {
                            limit: 1_000,
                            offset: 0,
                        },
                    )
                    .await
                    .map_err(|error| {
                        self.log_repository_error(context, tag, &error);
                        UsecaseError::Repository(error)
                    })?;
                let stock_on_hand: i64 = holdings.items.iter().map(|item| item.stock).sum();

                removed_skus.push(RemovedSku {
                    sku_id: sku.id,
                    selection_key: key.clone(),
                    stock_on_hand,
                });
            }

            let destroys_stock = removed_skus.iter().any(|sku| sku.stock_on_hand > 0);

            let plan = SkuRegenerationPlan {
                created_keys: created_keys.clone(),
                removed_skus: removed_skus.clone(),
                retained_keys,
                destroys_stock,
            };

            let plan_meta = Meta::from([
                ("product_id".into(), input.product_id.into()),
                ("created_count".into(), (created_keys.len() as u64).into()),
                ("removed_count".into(), (removed_skus.len() as u64).into()),
                ("destroys_stock".into(), destroys_stock.into()),
            ]);
            self.logger.info(
                context,
                tag,
                "computed the SKU regeneration plan",
                Some(&plan_meta),
            );

            if input.dry_run {
                return Ok(plan);
            }

            if destroys_stock {
                self.logger.warn(
                    context,
                    tag,
                    "SKU regeneration will destroy stock because a removed SKU is still held somewhere",
                    Some(&plan_meta),
                );
            }

            // The removed SKUs take their image rows with them. Read the keys now,
            // while the rows still exist, so the objects can be removed once the
            // transaction commits — otherwise the bucket keeps pictures for SKUs that
            // no longer exist.
            let removed_ids: Vec<i64> = removed_skus.iter().map(|sku| sku.sku_id).collect();
            let image_keys = self
                .sku_images
                .list_object_keys_of_skus(context, None, removed_ids)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            /*
             * The generator's inputs, read before the transaction.
             *
             * It needs the product's code and the suffixes already in use, and the
             * rows it reads must be the ones the delete below is about to remove,
             * so numbering never reuses a live SKU's code.
             */
            let (prefix, next_no) = self.code_seed(context, input.product_id, tag).await?;

            let skus = Arc::clone(&self.skus);
            let scoped = context.clone();
            let product_id = input.product_id;
            let desired_for_tx = desired.clone();
            let removed_for_tx = removed_skus.clone();

            let result = self
                .transactor
                .with_tx(move |executor| {
                    let skus = Arc::clone(&skus);
                    let scoped = scoped.clone();
                    let desired = desired_for_tx.clone();
                    let removed = removed_for_tx.clone();
                    let prefix = prefix.clone();
                    Box::pin(async move {
                        for sku in &removed {
                            skus.delete(&scoped, Some(executor), sku.sku_id).await?;
                        }

                        let mut created = Vec::new();
                        for (key, selection_ids) in &desired {
                            let exists = skus
                                .find_by_selection_key(&scoped, Some(executor), product_id, key)
                                .await?;
                            if exists.is_none() {
                                let sku = skus
                                    .create(
                                        &scoped,
                                        Some(executor),
                                        CreateArgs {
                                            product_id,
                                            selection_key: key.clone(),
                                            // Numbered as the combinations are built, so a
                                            // fresh design reads 01, 02, 03. The seed is the
                                            // highest suffix *in use*, so the first new one is
                                            // one past it — an empty gallery starts at 01, not 00.
                                            code: format!(
                                                "{prefix}-{:02}",
                                                next_no + created.len() as u32 + 1
                                            ),
                                            barcode: None,
                                            variant_selection_ids: selection_ids.clone(),
                                            created_by: scoped.actor_id(),
                                        },
                                    )
                                    .await?;
                                created.push(sku);
                            }
                        }

                        Ok::<_, UsecaseError>(created)
                    })
                })
                .await;

            match result {
                Ok(created) => {
                    for key in &image_keys {
                        if let Err(error) = self
                            .storage
                            .remove(context, ObjectScope::ProductImage, key)
                            .await
                        {
                            self.logger.warn(
                                context,
                                tag,
                                "a removed SKU's image object could not be purged",
                                Some(&Meta::from([("error_code".into(), error.code().into())])),
                            );
                        }
                    }

                    let meta = Meta::from([
                        ("product_id".into(), input.product_id.into()),
                        ("created_count".into(), (created.len() as u64).into()),
                        ("removed_count".into(), (removed_skus.len() as u64).into()),
                        ("image_count".into(), (image_keys.len() as u64).into()),
                    ]);
                    self.logger
                        .info(context, tag, "SKU regeneration applied", Some(&meta));

                    Ok(SkuRegenerationPlan {
                        created_keys,
                        removed_skus,
                        retained_keys: plan.retained_keys,
                        destroys_stock,
                    })
                }
                Err(error) => {
                    self.log_usecase_error(context, tag, &error);
                    Err(error)
                }
            }
        })
    }
}

/// Keeps the imported set type used by the diff explicit.
#[allow(dead_code)]
type _KeySet = BTreeSet<String>;
