use std::sync::Arc;

use crate::{
    application::shared::permissions::{
        PRODUCT_CREATE, PRODUCT_DELETE, PRODUCT_GET, PRODUCT_LIST, PRODUCT_UPDATE,
    },
    domain::{
        contracts::{
            repository::{
                Pagination,
                product::{CreateArgs, ListArgs, ProductRepository, UpdateArgs},
                product_image::ProductImageRepository,
                product_sku_image::ProductSkuImageRepository,
            },
            storage::{ObjectScope, ObjectStorage},
            utility::Logger,
            validator::ProductValidator,
        },
        models::{
            AppContext, RepositoryError, UsecaseError, ValidatorError, entity::Product,
            logger::Meta,
        },
        usecases::{
            PageSlice, UsecaseFuture,
            catalog::product::{CreateProduct, ListProducts, ManageProduct, UpdateProduct},
            shared::PermissionGuard,
        },
    },
};

/// Trim a supplied optional value, and read blank as absent.
///
/// A form sends an empty string for "no code", and storing that would put a real
/// empty row under the unique index — the second product without a code would then
/// collide with the first.
fn normalized(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub struct ProductManagement {
    products: Arc<dyn ProductRepository>,
    product_images: Arc<dyn ProductImageRepository>,
    sku_images: Arc<dyn ProductSkuImageRepository>,
    storage: Arc<dyn ObjectStorage>,
    permission_guard: Arc<dyn PermissionGuard>,
    validator: Arc<dyn ProductValidator>,
    logger: Arc<dyn Logger>,
}

impl ProductManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        products: Arc<dyn ProductRepository>,
        product_images: Arc<dyn ProductImageRepository>,
        sku_images: Arc<dyn ProductSkuImageRepository>,
        storage: Arc<dyn ObjectStorage>,
        permission_guard: Arc<dyn PermissionGuard>,
        validator: Arc<dyn ProductValidator>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            products,
            product_images,
            sku_images,
            storage,
            permission_guard,
            validator,
            logger,
        }
    }

    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    fn log_validation_error(&self, context: &AppContext, tag: &str, error: &ValidatorError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }
}

impl ManageProduct for ProductManagement {
    fn create_product<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateProduct,
    ) -> UsecaseFuture<'a, Product> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_CREATE])
                .await?;

            if let Err(error) = self.validator.brand(context, &input.brand) {
                self.log_validation_error(context, "application/catalog/product/create", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Err(error) = self.validator.model(context, &input.model) {
                self.log_validation_error(context, "application/catalog/product/create", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Err(error) = self.validator.manufacturer(context, &input.manufacturer) {
                self.log_validation_error(context, "application/catalog/product/create", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Err(error) = self.validator.description(context, &input.description) {
                self.log_validation_error(context, "application/catalog/product/create", &error);
                return Err(UsecaseError::Validation(error));
            }

            // A code is stored uppercase, so `idr` and `IDR` are one currency and the
            // shape the field promises is the shape the row holds.
            let currency = input.currency.trim().to_uppercase();
            if let Err(error) = self.validator.currency(context, &currency) {
                self.log_validation_error(context, "application/catalog/product/create", &error);
                return Err(UsecaseError::Validation(error));
            }

            /*
             * The code is required now, not optional.
             *
             * It is the item's operational identifier, so a product without one could
             * not be labelled or imported. The dashboard fills it in before the form
             * is shown; a client that sends nothing is refused rather than stored with
             * a hole.
             */
            let code = normalized(input.code);
            let Some(code) = &code else {
                self.log_validation_error(
                    context,
                    "application/catalog/product/create",
                    &ValidatorError::ProductCodeRequired,
                );
                return Err(UsecaseError::Validation(
                    ValidatorError::ProductCodeRequired,
                ));
            };
            if let Err(error) = self.validator.code(context, code) {
                self.log_validation_error(context, "application/catalog/product/create", &error);
                return Err(UsecaseError::Validation(error));
            }

            match self
                .products
                .create(
                    context,
                    None,
                    CreateArgs {
                        brand: input.brand,
                        model: input.model,
                        manufacturer: input.manufacturer,
                        description: input.description,
                        code: Some(code.clone()),
                        currency,
                        created_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(product) => {
                    let meta = Meta::from([("product_id".into(), product.id.into())]);
                    self.logger.info(
                        context,
                        "application/catalog/product/create",
                        "product created",
                        Some(&meta),
                    );
                    Ok(product)
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/product/create",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn update_product<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateProduct,
    ) -> UsecaseFuture<'a, Product> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_UPDATE])
                .await?;

            if let Some(brand) = &input.brand
                && let Err(error) = self.validator.brand(context, brand)
            {
                self.log_validation_error(context, "application/catalog/product/update", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Some(model) = &input.model
                && let Err(error) = self.validator.model(context, model)
            {
                self.log_validation_error(context, "application/catalog/product/update", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Some(manufacturer) = &input.manufacturer
                && let Err(error) = self.validator.manufacturer(context, manufacturer)
            {
                self.log_validation_error(context, "application/catalog/product/update", &error);
                return Err(UsecaseError::Validation(error));
            }
            if let Some(description) = &input.description
                && let Err(error) = self.validator.description(context, description)
            {
                self.log_validation_error(context, "application/catalog/product/update", &error);
                return Err(UsecaseError::Validation(error));
            }

            /*
             * The currency only changes while the product is unpriced.
             *
             * A price row is an amount and no currency, so the product's code is the
             * only thing that says what the amount means. Changing it after a price
             * exists would silently reinterpret the money rather than convert it. The
             * edit form shows the field as read-only once a price exists; this is the
             * authority behind that, for any other caller.
             */
            let currency = match &input.currency {
                Some(value) => {
                    let value = value.trim().to_uppercase();
                    if let Err(error) = self.validator.currency(context, &value) {
                        self.log_validation_error(
                            context,
                            "application/catalog/product/update",
                            &error,
                        );
                        return Err(UsecaseError::Validation(error));
                    }
                    let existing = match self.products.find_by_id(context, None, input.id).await {
                        Ok(found) => found,
                        Err(error) => {
                            self.log_repository_error(
                                context,
                                "application/catalog/product/update",
                                &error,
                            );
                            return Err(UsecaseError::Repository(error));
                        }
                    };
                    if let Some(existing) = existing
                        && existing.currency != value
                        && existing.has_prices
                    {
                        self.log_validation_error(
                            context,
                            "application/catalog/product/update",
                            &ValidatorError::ProductCurrencyLocked,
                        );
                        return Err(UsecaseError::Validation(
                            ValidatorError::ProductCurrencyLocked,
                        ));
                    }
                    Some(value)
                }
                None => None,
            };

            /*
             * A sent code is validated; an unsent one stays untouched.
             *
             * An empty string no longer clears it: the column is required, so a
             * request to blank it is refused in the same voice as a missing one.
             */
            let code = if input.set_code {
                normalized(input.code)
            } else {
                None
            };
            if input.set_code && code.is_none() {
                self.log_validation_error(
                    context,
                    "application/catalog/product/update",
                    &ValidatorError::ProductCodeRequired,
                );
                return Err(UsecaseError::Validation(
                    ValidatorError::ProductCodeRequired,
                ));
            }
            if let Some(code) = &code
                && let Err(error) = self.validator.code(context, code)
            {
                self.log_validation_error(context, "application/catalog/product/update", &error);
                return Err(UsecaseError::Validation(error));
            }

            match self
                .products
                .update(
                    context,
                    None,
                    input.id,
                    UpdateArgs {
                        brand: input.brand,
                        model: input.model,
                        manufacturer: input.manufacturer,
                        description: input.description,
                        code,
                        set_code: input.set_code,
                        currency,
                        updated_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(product) => {
                    let meta = Meta::from([("product_id".into(), product.id.into())]);
                    self.logger.info(
                        context,
                        "application/catalog/product/update",
                        "product updated",
                        Some(&meta),
                    );
                    Ok(product)
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/product/update",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn delete_product<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_DELETE])
                .await?;

            let tag = "application/catalog/product/delete";

            // The rows cascade, but the objects do not: read every key this product
            // owns before the delete, then remove the objects after it commits. A
            // failure here would leave the bucket holding pictures no row names.
            let mut keys = self
                .product_images
                .list_object_keys(context, None, id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;
            let sku_keys = self
                .sku_images
                .list_object_keys_for_product(context, None, id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;
            keys.extend(sku_keys.into_iter().map(|key| key.object_key));

            match self.products.delete(context, None, id).await {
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
                                "a product image object could not be removed after delete",
                                Some(&Meta::from([("error_code".into(), error.code().into())])),
                            );
                        }
                    }

                    let meta = Meta::from([
                        ("product_id".into(), id.into()),
                        ("image_count".into(), (keys.len() as u64).into()),
                    ]);
                    self.logger.warn(
                        context,
                        tag,
                        "product deleted; its variants, SKUs, prices, stock, and images were cascaded",
                        Some(&meta),
                    );
                    Ok(())
                }
                Err(error) => {
                    self.log_repository_error(
                        context,
                        "application/catalog/product/delete",
                        &error,
                    );
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn list_products<'a>(
        &'a self,
        context: &'a AppContext,
        request: ListProducts,
    ) -> UsecaseFuture<'a, PageSlice<Product>> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_LIST])
                .await?;

            self.products
                .list(
                    context,
                    None,
                    ListArgs {
                        brand_contains: request.brand_contains,
                        name_contains: request.name_contains,
                        pagination: Pagination {
                            limit: request.page.limit,
                            offset: request.page.offset,
                        },
                    },
                )
                .await
                .map_err(|error| {
                    self.log_repository_error(context, "application/catalog/product/list", &error);
                    UsecaseError::Repository(error)
                })
        })
    }

    fn get_product<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, Product> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_GET])
                .await?;

            match self.products.find_by_id(context, None, id).await {
                Ok(Some(product)) => Ok(product),
                Ok(None) => {
                    self.logger.error(
                        context,
                        "application/catalog/product/get",
                        "product was not found",
                        Some(&Meta::from([("product_id".into(), id.into())])),
                    );
                    Err(UsecaseError::Repository(RepositoryError::ProductNotFound))
                }
                Err(error) => {
                    self.log_repository_error(context, "application/catalog/product/get", &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }
}
