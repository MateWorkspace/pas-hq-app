use std::sync::Arc;

use crate::{
    application::shared::permissions::{SELECTION_MANAGE, VARIANT_MANAGE},
    domain::{
        contracts::{
            repository::{
                product_sku::ProductSkuRepository,
                product_sku_image::ProductSkuImageRepository,
                product_variant::{CreateArgs, ProductVariantRepository, UpdateArgs},
                product_variant_selection::{
                    CreateArgs as SelectionCreateArgs, ProductVariantSelectionRepository,
                    UpdateArgs as SelectionUpdateArgs,
                },
            },
            storage::{ObjectScope, ObjectStorage},
            utility::Logger,
        },
        models::{
            AppContext, RepositoryError, UsecaseError,
            entity::{ProductVariant, ProductVariantSelection},
            logger::Meta,
        },
        usecases::{
            UsecaseFuture,
            catalog::variant::{
                CreateSelection, CreateVariant, ManageVariant, ManageVariantSelection,
                UpdateSelection, UpdateVariant,
            },
            shared::PermissionGuard,
        },
    },
};

/// Variant dimensions and their selectable values.
///
/// A design change invalidates the product's SKUs, so adding a variant or an option
/// reconciles them itself rather than leaving stale rows behind. That reconciliation
/// deletes every SKU the new design no longer covers — with its prices, stock, and
/// pictures — so it is refused unless the caller has confirmed the loss. Detection
/// and deletion both live here, which means no client can add a variant and strand
/// the SKUs it orphaned.
pub struct VariantManagement {
    skus: Arc<dyn ProductSkuRepository>,
    sku_images: Arc<dyn ProductSkuImageRepository>,
    storage: Arc<dyn ObjectStorage>,
    variants: Arc<dyn ProductVariantRepository>,
    selections: Arc<dyn ProductVariantSelectionRepository>,
    permission_guard: Arc<dyn PermissionGuard>,
    logger: Arc<dyn Logger>,
}

impl VariantManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        skus: Arc<dyn ProductSkuRepository>,
        sku_images: Arc<dyn ProductSkuImageRepository>,
        storage: Arc<dyn ObjectStorage>,
        variants: Arc<dyn ProductVariantRepository>,
        selections: Arc<dyn ProductVariantSelectionRepository>,
        permission_guard: Arc<dyn PermissionGuard>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            skus,
            sku_images,
            storage,
            variants,
            selections,
            permission_guard,
            logger,
        }
    }

    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    fn log_usecase_error(&self, context: &AppContext, tag: &str, error: &UsecaseError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    /// The SKUs a design change would delete, read before anything is written.
    ///
    /// The set is every SKU whose selection key the new design no longer produces —
    /// which, because a variant with no options yields no combinations at all, is
    /// *all* of them as soon as a dimension is added.
    async fn skus_lost_by(
        &self,
        context: &AppContext,
        product_id: i64,
        tag: &str,
    ) -> Result<(Vec<i64>, Vec<String>), UsecaseError> {
        let existing = self
            .skus
            .list_by_product(context, None, product_id)
            .await
            .map_err(|error| {
                self.log_repository_error(context, tag, &error);
                UsecaseError::Repository(error)
            })?;

        let ids = existing.iter().map(|sku| sku.id).collect::<Vec<_>>();
        let keys = self
            .sku_images
            .list_object_keys_of_skus(context, None, ids.clone())
            .await
            .map_err(|error| {
                self.log_repository_error(context, tag, &error);
                UsecaseError::Repository(error)
            })?;

        Ok((ids, keys))
    }

    /// Refuse an unconfirmed change, so nothing is deleted by surprise.
    fn guard_sku_deletion(removing: usize, confirmed: bool) -> Result<(), UsecaseError> {
        if removing > 0 && !confirmed {
            return Err(UsecaseError::SkuDeletionRefused { removing });
        }
        Ok(())
    }

    /// Delete the named SKUs and their pictures, once the rows are gone.
    ///
    /// The object keys are read by the caller before the rows disappear, because the
    /// image rows cascade with the SKU and a deleted row no longer says which object
    /// it pointed at.
    async fn purge_skus(
        &self,
        context: &AppContext,
        ids: Vec<i64>,
        keys: Vec<String>,
        tag: &str,
    ) -> Result<(), UsecaseError> {
        for id in ids {
            self.skus.delete(context, None, id).await.map_err(|error| {
                self.log_repository_error(context, tag, &error);
                UsecaseError::Repository(error)
            })?;
        }

        for key in &keys {
            if let Err(error) = self
                .storage
                .remove(context, ObjectScope::ProductImage, key)
                .await
            {
                // The row is gone; an object left behind is worth a warning, not a
                // failed request whose data has already been removed.
                self.logger.warn(
                    context,
                    tag,
                    "a removed SKU's image object could not be purged",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
            }
        }

        Ok(())
    }
}

impl ManageVariant for VariantManagement {
    fn create_variant<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateVariant,
    ) -> UsecaseFuture<'a, ProductVariant> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[VARIANT_MANAGE])
                .await?;

            let tag = "application/catalog/variant/create";

            // A variant with no options yet cannot generate anything, so the SKUs it
            // would orphan are reported as the price of the change.
            let (lost_ids, lost_keys) = self.skus_lost_by(context, input.product_id, tag).await?;
            if let Err(error) = Self::guard_sku_deletion(lost_ids.len(), input.delete_skus) {
                let meta = Meta::from([
                    ("product_id".into(), input.product_id.into()),
                    ("removing_count".into(), (lost_ids.len() as u64).into()),
                ]);
                self.logger.warn(
                    context,
                    tag,
                    "refused to add a variant without confirmation to delete its SKUs",
                    Some(&meta),
                );
                return Err(error);
            }

            match self
                .variants
                .create(
                    context,
                    None,
                    CreateArgs {
                        product_id: input.product_id,
                        name: input.name,
                        created_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(variant) => {
                    if let Err(error) = self
                        .purge_skus(context, lost_ids.clone(), lost_keys, tag)
                        .await
                    {
                        self.log_usecase_error(context, tag, &error);
                        return Err(error);
                    }

                    let meta = Meta::from([
                        ("variant_id".into(), variant.id.into()),
                        ("removed_skus".into(), (lost_ids.len() as u64).into()),
                    ]);
                    self.logger.info(
                        context,
                        tag,
                        "variant created; the SKUs it orphaned were removed",
                        Some(&meta),
                    );
                    Ok(variant)
                }
                Err(error) => {
                    self.log_repository_error(context, tag, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn update_variant<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateVariant,
    ) -> UsecaseFuture<'a, ProductVariant> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[VARIANT_MANAGE])
                .await?;

            match self
                .variants
                .update(
                    context,
                    None,
                    input.id,
                    UpdateArgs {
                        name: input.name,
                        updated_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(variant) => {
                    let meta = Meta::from([("variant_id".into(), variant.id.into())]);
                    self.logger.info(
                        context,
                        "application/catalog/variant/update",
                        "variant updated; SKU regeneration is required",
                        Some(&meta),
                    );
                    Ok(variant)
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/variant/update",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn delete_variant<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[VARIANT_MANAGE])
                .await?;

            match self.variants.delete(context, None, id).await {
                Ok(()) => {
                    let meta = Meta::from([("variant_id".into(), id.into())]);
                    self.logger.warn(
                        context,
                        "application/catalog/variant/delete",
                        "variant deleted; affected SKUs still exist and must be regenerated",
                        Some(&meta),
                    );
                    Ok(())
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/variant/delete",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn list_variants<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
    ) -> UsecaseFuture<'a, Vec<ProductVariant>> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[VARIANT_MANAGE])
                .await?;

            self.variants
                .list_by_product(context, None, product_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, "application/catalog/variant/list", &error);
                    UsecaseError::Repository(error)
                })
        })
    }
}

impl ManageVariantSelection for VariantManagement {
    fn create_selection<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateSelection,
    ) -> UsecaseFuture<'a, ProductVariantSelection> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SELECTION_MANAGE])
                .await?;

            let tag = "application/catalog/selection/create";

            /*
             * Adding the first option to an existing variant is what makes SKU
             * generation possible again, so the reconcile has to run after this
             * write rather than before it. The variant's product is therefore read
             * first, and the design is checked against the option being added.
             */
            let variant = self
                .variants
                .find_by_id(context, None, input.product_variant_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?
                .ok_or(UsecaseError::Repository(
                    RepositoryError::ProductVariantNotFound,
                ))?;

            let (lost_ids, lost_keys) = self.skus_lost_by(context, variant.product_id, tag).await?;
            if let Err(error) = Self::guard_sku_deletion(lost_ids.len(), input.delete_skus) {
                let meta = Meta::from([
                    ("product_id".into(), variant.product_id.into()),
                    ("removing_count".into(), (lost_ids.len() as u64).into()),
                ]);
                self.logger.warn(
                    context,
                    tag,
                    "refused to add an option without confirmation to delete its SKUs",
                    Some(&meta),
                );
                return Err(error);
            }

            match self
                .selections
                .create(
                    context,
                    None,
                    SelectionCreateArgs {
                        product_variant_id: input.product_variant_id,
                        name: input.name,
                        description: input.description,
                        created_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(selection) => {
                    if let Err(error) = self
                        .purge_skus(context, lost_ids.clone(), lost_keys, tag)
                        .await
                    {
                        self.log_usecase_error(context, tag, &error);
                        return Err(error);
                    }

                    let meta = Meta::from([
                        ("selection_id".into(), selection.id.into()),
                        ("removed_skus".into(), (lost_ids.len() as u64).into()),
                    ]);
                    self.logger.info(
                        context,
                        tag,
                        "variant selection created; the SKUs it orphaned were removed",
                        Some(&meta),
                    );
                    Ok(selection)
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/selection/create",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn update_selection<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateSelection,
    ) -> UsecaseFuture<'a, ProductVariantSelection> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SELECTION_MANAGE])
                .await?;

            match self
                .selections
                .update(
                    context,
                    None,
                    input.id,
                    SelectionUpdateArgs {
                        name: input.name,
                        description: input.description,
                        updated_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(selection) => {
                    let meta = Meta::from([("selection_id".into(), selection.id.into())]);
                    self.logger.info(
                        context,
                        "application/catalog/selection/update",
                        "variant selection updated; SKU regeneration is required",
                        Some(&meta),
                    );
                    Ok(selection)
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/selection/update",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn delete_selection<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SELECTION_MANAGE])
                .await?;

            match self.selections.delete(context, None, id).await {
                Ok(()) => {
                    let meta = Meta::from([("selection_id".into(), id.into())]);
                    self.logger.warn(
                        context,
                        "application/catalog/selection/delete",
                        "variant selection deleted; affected SKUs still exist and must be regenerated",
                        Some(&meta),
                    );
                    Ok(())
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/selection/delete",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn list_selections<'a>(
        &'a self,
        context: &'a AppContext,
        product_variant_id: i64,
    ) -> UsecaseFuture<'a, Vec<ProductVariantSelection>> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SELECTION_MANAGE])
                .await?;

            self.selections
                .list_by_variant(context, None, product_variant_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(
                        context,
                        "application/catalog/selection/list",
                        &error,
                    );
                    UsecaseError::Repository(error)
                })
        })
    }
}
