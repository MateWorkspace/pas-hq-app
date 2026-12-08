use std::{collections::HashMap, sync::Arc};

use crate::{
    application::shared::permissions::{PRODUCT_UPDATE, SKU_UPDATE},
    domain::{
        contracts::{
            caching::{ImageCountCache, ImageScope},
            repository::{
                product::ProductRepository,
                product_image::{CreateImageArgs, ProductImageRepository},
                product_sku::ProductSkuRepository,
                product_sku_image::{CreateImageArgs as SkuImageArgs, ProductSkuImageRepository},
            },
            storage::{ObjectScope, ObjectStorage},
            utility::Logger,
            validator::ProductValidator,
        },
        models::{
            AppContext, RepositoryError, StorageError, UsecaseError, ValidatorError,
            logger::Meta,
            storage::{product_image_key, sku_image_key},
        },
        usecases::{
            UsecaseFuture,
            catalog::image::{
                ManageProductImage, ManageSkuImage, UploadImage, product_image_view, sku_image_view,
            },
            shared::PermissionGuard,
        },
    },
};

/// The largest product image accepted, after decoding.
///
/// The same ceiling as an avatar. A product photograph is displayed at several
/// hundred pixels, which 5 MB comfortably covers; the router's body limit is sized
/// just above this one, so the declared limit is the one that actually decides.
const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;

/// How many pictures one product may hold.
///
/// A gallery is browsed, not dumped: past a dozen the cover is no longer findable
/// and the page that lists them grows without telling anyone anything new.
const MAX_PRODUCT_IMAGES: u64 = 12;

/// How many pictures one SKU may hold.
///
/// A combination needs enough to show its colour or fit, and no more; the SKU list
/// renders these as row thumbnails, where the third one is already invisible.
const MAX_SKU_IMAGES: u64 = 4;

/// The largest edge an image may have. Past this it is refused rather than resized:
/// the browser is not producing these, so a 20000-pixel source is either a mistake or
/// a decompression bomb.
const MAX_IMAGE_EDGE: u32 = 8_192;

/// Pictures of products and of their SKUs.
///
/// One type serves both owners: the rows differ only in which id they carry, the
/// rules are identical, and a second near-copy would drift. The scope parameter on
/// every storage call is what keeps a product's object under the product folder and a
/// SKU's under its own.
pub struct ImageManagement {
    image_count_cache: Arc<dyn ImageCountCache>,
    products: Arc<dyn ProductRepository>,
    product_images: Arc<dyn ProductImageRepository>,
    skus: Arc<dyn ProductSkuRepository>,
    sku_images: Arc<dyn ProductSkuImageRepository>,
    storage: Arc<dyn ObjectStorage>,
    permission_guard: Arc<dyn PermissionGuard>,
    validator: Arc<dyn ProductValidator>,
    logger: Arc<dyn Logger>,
}

impl ImageManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        image_count_cache: Arc<dyn ImageCountCache>,
        products: Arc<dyn ProductRepository>,
        product_images: Arc<dyn ProductImageRepository>,
        skus: Arc<dyn ProductSkuRepository>,
        sku_images: Arc<dyn ProductSkuImageRepository>,
        storage: Arc<dyn ObjectStorage>,
        permission_guard: Arc<dyn PermissionGuard>,
        validator: Arc<dyn ProductValidator>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            image_count_cache,
            products,
            product_images,
            skus,
            sku_images,
            storage,
            permission_guard,
            validator,
            logger,
        }
    }

    /// The current picture count for a gallery, through the cache.
    ///
    /// A miss reads the repository and caches what it found. Any cache failure is
    /// swallowed by the adapter and simply reads as a miss, so the count is always
    /// answerable — which matters because it gates a write.
    async fn image_count(
        &self,
        context: &AppContext,
        scope: ImageScope,
        owner_id: i64,
    ) -> Result<u64, UsecaseError> {
        if let Some(count) = self.image_count_cache.get(context, scope, owner_id).await {
            return Ok(count);
        }

        let tag = "application/catalog/image/count";
        let count = match scope {
            ImageScope::Product => self
                .product_images
                .count_by_product(context, None, owner_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?,
            ImageScope::Sku => self
                .sku_images
                .count_by_sku(context, None, owner_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?,
        };

        self.image_count_cache
            .set(context, scope, owner_id, count)
            .await;
        Ok(count)
    }

    /// Refuse an upload that would take a gallery past its limit.
    ///
    /// Checked before storage is touched, so a refused upload never writes an
    /// object that would then have to be cleaned up.
    async fn ensure_room(
        &self,
        context: &AppContext,
        scope: ImageScope,
        owner_id: i64,
        limit: u64,
    ) -> Result<(), UsecaseError> {
        let count = self.image_count(context, scope, owner_id).await?;
        if count >= limit {
            let meta = Meta::from([
                ("scope".into(), scope.as_str().into()),
                ("owner_id".into(), owner_id.into()),
                ("count".into(), count.into()),
                ("limit".into(), limit.into()),
            ]);
            self.logger.warn(
                context,
                "application/catalog/image/limit",
                "refused an upload that would exceed the gallery limit",
                Some(&meta),
            );
            return Err(UsecaseError::ImageLimitReached { scope, limit });
        }
        Ok(())
    }

    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }

    /// The extension for a decoded image, or the reason it is not one we accept.
    ///
    /// Derived from the decoded bytes rather than the reported MIME type: a caller
    /// controls what it claims, and the extension becomes part of an object key.
    fn validated_extension(input: &UploadImage) -> Result<&'static str, UsecaseError> {
        if input.content.is_empty() || input.content.len() > MAX_IMAGE_BYTES {
            return Err(UsecaseError::Storage(StorageError::WriteFailed));
        }

        let format = image::guess_format(&input.content)
            .map_err(|_| UsecaseError::Storage(StorageError::WriteFailed))?;

        let extension = match format {
            image::ImageFormat::Jpeg => "jpg",
            image::ImageFormat::Png => "png",
            image::ImageFormat::WebP => "webp",
            _ => return Err(UsecaseError::Storage(StorageError::WriteFailed)),
        };

        let dimensions =
            image::ImageReader::with_format(std::io::Cursor::new(&input.content), format)
                .into_dimensions()
                .map_err(|_| UsecaseError::Storage(StorageError::WriteFailed))?;
        if dimensions.0 == 0
            || dimensions.1 == 0
            || dimensions.0 > MAX_IMAGE_EDGE
            || dimensions.1 > MAX_IMAGE_EDGE
        {
            return Err(UsecaseError::Storage(StorageError::WriteFailed));
        }

        Ok(extension)
    }

    fn validate_alt_text(
        &self,
        context: &AppContext,
        tag: &str,
        alt_text: &str,
    ) -> Result<(), UsecaseError> {
        match self.validator.alt_text(context, alt_text) {
            Ok(()) => Ok(()),
            Err(error) => {
                let meta = Meta::from([("error_code".into(), error.code().into())]);
                self.logger
                    .error(context, tag, &error.to_string(), Some(&meta));
                Err(UsecaseError::Validation(
                    ValidatorError::ImageAltTextTooLong,
                ))
            }
        }
    }

    /// Presign a URL, degrading to `None` rather than failing the read.
    async fn url_of(
        &self,
        context: &AppContext,
        tag: &str,
        scope: ObjectScope,
        key: &str,
    ) -> Option<String> {
        if !self.storage.configured() {
            return None;
        }
        match self.storage.presigned_url(context, scope, key).await {
            Ok(url) => Some(url),
            Err(error) => {
                self.logger.warn(
                    context,
                    tag,
                    "an image URL could not be presigned",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
                None
            }
        }
    }

    /// Remove stored objects, warning rather than failing.
    ///
    /// The row is already gone by the time this runs, so a failed removal is a cleanup
    /// problem, not a failed request — the same treatment an avatar removal gets.
    async fn purge(&self, context: &AppContext, tag: &str, scope: ObjectScope, keys: &[String]) {
        for key in keys {
            if let Err(error) = self.storage.remove(context, scope, key).await {
                self.logger.warn(
                    context,
                    tag,
                    "an image object could not be removed",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
            }
        }
    }

    fn ensure_storage(&self) -> Result<(), UsecaseError> {
        if self.storage.configured() {
            Ok(())
        } else {
            Err(UsecaseError::Storage(StorageError::NotConfigured))
        }
    }
}

impl ManageProductImage for ImageManagement {
    fn list_product_images<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
    ) -> UsecaseFuture<'a, Vec<crate::domain::usecases::catalog::image::ImageView>> {
        Box::pin(async move {
            let tag = "application/catalog/image/product/list";
            let rows = self
                .product_images
                .list_by_product(context, None, product_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            let mut views = Vec::with_capacity(rows.len());
            for row in rows {
                let url = self
                    .url_of(context, tag, ObjectScope::ProductImage, &row.object_key)
                    .await;
                views.push(product_image_view(row, url));
            }
            Ok(views)
        })
    }

    fn upload_product_image<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
        input: UploadImage,
    ) -> UsecaseFuture<'a, crate::domain::usecases::catalog::image::ImageView> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_UPDATE])
                .await?;
            self.ensure_storage()?;

            let tag = "application/catalog/image/product/upload";
            self.validate_alt_text(context, tag, &input.alt_text)?;
            self.ensure_room(context, ImageScope::Product, product_id, MAX_PRODUCT_IMAGES)
                .await?;
            let extension = Self::validated_extension(&input)?;
            let content_type = match extension {
                "png" => "image/png",
                "webp" => "image/webp",
                _ => "image/jpeg",
            };

            // The product must exist before its folder means anything; this also
            // produces the 404 rather than a foreign-key failure later.
            self.products
                .find_by_id(context, None, product_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?
                .ok_or(UsecaseError::Repository(RepositoryError::ProductNotFound))?;

            let object_key = product_image_key(product_id, extension);

            // Object first: a row pointing at a missing object renders as a broken
            // image, which is worse than a gallery that is one picture short.
            self.storage
                .store(
                    context,
                    ObjectScope::ProductImage,
                    &object_key,
                    input.content,
                    content_type,
                )
                .await?;

            let created = self
                .product_images
                .create(
                    context,
                    None,
                    CreateImageArgs {
                        product_id,
                        object_key: object_key.clone(),
                        alt_text: input.alt_text,
                        created_by: context.actor_id(),
                    },
                )
                .await;

            match created {
                Ok(image) => {
                    let meta = Meta::from([
                        ("product_id".into(), product_id.into()),
                        ("image_id".into(), image.id.into()),
                    ]);
                    self.logger
                        .info(context, tag, "product image stored", Some(&meta));
                    let url = self
                        .url_of(context, tag, ObjectScope::ProductImage, &object_key)
                        .await;
                    Ok(product_image_view(image, url))
                }
                Err(error) => {
                    // The row was not written, so the object it would have named is
                    // unreachable: remove it rather than leave an orphan.
                    self.purge(context, tag, ObjectScope::ProductImage, &[object_key])
                        .await;
                    self.log_repository_error(context, tag, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn update_product_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
        alt_text: Option<String>,
    ) -> UsecaseFuture<'a, crate::domain::usecases::catalog::image::ImageView> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_UPDATE])
                .await?;

            let tag = "application/catalog/image/product/update";
            let Some(alt_text) = alt_text else {
                // Nothing to change, but the caller still gets the current row.
                let image = self
                    .product_images
                    .find_by_id(context, None, image_id)
                    .await
                    .map_err(|error| {
                        self.log_repository_error(context, tag, &error);
                        UsecaseError::Repository(error)
                    })?
                    .ok_or(UsecaseError::Repository(
                        RepositoryError::ProductImageNotFound,
                    ))?;
                let url = self
                    .url_of(context, tag, ObjectScope::ProductImage, &image.object_key)
                    .await;
                return Ok(product_image_view(image, url));
            };

            self.validate_alt_text(context, tag, &alt_text)?;

            let image = self
                .product_images
                .update_alt_text(context, None, image_id, alt_text, context.actor_id())
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            let meta = Meta::from([("image_id".into(), image.id.into())]);
            self.logger
                .info(context, tag, "product image updated", Some(&meta));

            let url = self
                .url_of(context, tag, ObjectScope::ProductImage, &image.object_key)
                .await;
            Ok(product_image_view(image, url))
        })
    }

    fn reorder_product_images<'a>(
        &'a self,
        context: &'a AppContext,
        product_id: i64,
        ordered_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, Vec<crate::domain::usecases::catalog::image::ImageView>> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_UPDATE])
                .await?;

            let tag = "application/catalog/image/product/reorder";
            let rows = self
                .product_images
                .reorder(context, None, product_id, ordered_ids, context.actor_id())
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            let meta = Meta::from([("product_id".into(), product_id.into())]);
            self.logger
                .info(context, tag, "product gallery reordered", Some(&meta));

            let mut views = Vec::with_capacity(rows.len());
            for row in rows {
                let url = self
                    .url_of(context, tag, ObjectScope::ProductImage, &row.object_key)
                    .await;
                views.push(product_image_view(row, url));
            }
            Ok(views)
        })
    }

    fn remove_product_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[PRODUCT_UPDATE])
                .await?;

            let tag = "application/catalog/image/product/remove";
            let product_id = self
                .product_images
                .find_by_id(context, None, image_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?
                .ok_or(UsecaseError::Repository(
                    RepositoryError::ProductImageNotFound,
                ))?
                .product_id;

            let object_key = self
                .product_images
                .delete(context, None, image_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            // Deleting a middle picture leaves a gap in `position`, which would make
            // the cover wrong the next time the gallery is read at index 0. Re-derive
            // the order from the rows that remain.
            let remaining = self
                .product_images
                .list_by_product(context, None, product_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;
            let ordered: Vec<i64> = remaining.iter().map(|image| image.id).collect();
            if !ordered.is_empty() {
                self.product_images
                    .reorder(context, None, product_id, ordered, context.actor_id())
                    .await
                    .map_err(|error| {
                        self.log_repository_error(context, tag, &error);
                        UsecaseError::Repository(error)
                    })?;
            }

            self.purge(context, tag, ObjectScope::ProductImage, &[object_key])
                .await;

            let meta = Meta::from([
                ("product_id".into(), product_id.into()),
                ("image_id".into(), image_id.into()),
            ]);
            self.logger
                .warn(context, tag, "product image removed", Some(&meta));
            // One fewer picture, so a cached count would refuse the next upload.
            self.image_count_cache
                .remove(context, ImageScope::Product, product_id)
                .await;
            Ok(())
        })
    }

    fn product_covers<'a>(
        &'a self,
        context: &'a AppContext,
        product_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, HashMap<i64, String>> {
        Box::pin(async move {
            let tag = "application/catalog/image/product/covers";
            let mut covers = HashMap::new();
            if !self.storage.configured() {
                return Ok(covers);
            }

            for product_id in product_ids {
                let cover = match self
                    .product_images
                    .find_cover(context, None, product_id)
                    .await
                {
                    Ok(cover) => cover,
                    Err(error) => {
                        // One unreadable gallery must not blank the whole list.
                        self.logger.warn(
                            context,
                            tag,
                            "a product cover could not be read",
                            Some(&Meta::from([
                                ("product_id".into(), product_id.into()),
                                ("error_code".into(), error.code().into()),
                            ])),
                        );
                        None
                    }
                };
                if let Some(cover) = cover
                    && let Some(url) = self
                        .url_of(context, tag, ObjectScope::ProductImage, &cover.object_key)
                        .await
                {
                    covers.insert(product_id, url);
                }
            }
            Ok(covers)
        })
    }
}

impl ManageSkuImage for ImageManagement {
    fn list_sku_images<'a>(
        &'a self,
        context: &'a AppContext,
        sku_id: i64,
    ) -> UsecaseFuture<'a, Vec<crate::domain::usecases::catalog::image::ImageView>> {
        Box::pin(async move {
            let tag = "application/catalog/image/sku/list";
            let rows = self
                .sku_images
                .list_by_sku(context, None, sku_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            let mut views = Vec::with_capacity(rows.len());
            for row in rows {
                let url = self
                    .url_of(context, tag, ObjectScope::ProductImage, &row.object_key)
                    .await;
                views.push(sku_image_view(row, url));
            }
            Ok(views)
        })
    }

    fn upload_sku_image<'a>(
        &'a self,
        context: &'a AppContext,
        sku_id: i64,
        input: UploadImage,
    ) -> UsecaseFuture<'a, crate::domain::usecases::catalog::image::ImageView> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_UPDATE])
                .await?;
            self.ensure_storage()?;

            let tag = "application/catalog/image/sku/upload";
            self.validate_alt_text(context, tag, &input.alt_text)?;
            self.ensure_room(context, ImageScope::Sku, sku_id, MAX_SKU_IMAGES)
                .await?;
            let extension = Self::validated_extension(&input)?;
            let content_type = match extension {
                "png" => "image/png",
                "webp" => "image/webp",
                _ => "image/jpeg",
            };

            // A SKU key is nested under its product, so both ids are needed.
            let sku = self
                .skus
                .find_by_id(context, None, sku_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?
                .ok_or(UsecaseError::Repository(
                    RepositoryError::ProductSkuNotFound,
                ))?;

            let object_key = sku_image_key(sku.product_id, sku_id, extension);

            self.storage
                .store(
                    context,
                    ObjectScope::ProductImage,
                    &object_key,
                    input.content,
                    content_type,
                )
                .await?;

            let created = self
                .sku_images
                .create(
                    context,
                    None,
                    SkuImageArgs {
                        sku_id,
                        object_key: object_key.clone(),
                        alt_text: input.alt_text,
                        created_by: context.actor_id(),
                    },
                )
                .await;

            match created {
                Ok(image) => {
                    let meta = Meta::from([
                        ("sku_id".into(), sku_id.into()),
                        ("image_id".into(), image.id.into()),
                    ]);
                    self.logger
                        .info(context, tag, "SKU image stored", Some(&meta));
                    // The gallery's size changed, so its cached count is stale.
                    self.image_count_cache
                        .remove(context, ImageScope::Sku, sku_id)
                        .await;
                    let url = self
                        .url_of(context, tag, ObjectScope::ProductImage, &object_key)
                        .await;
                    Ok(sku_image_view(image, url))
                }
                Err(error) => {
                    self.purge(context, tag, ObjectScope::ProductImage, &[object_key])
                        .await;
                    self.log_repository_error(context, tag, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn update_sku_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
        alt_text: Option<String>,
    ) -> UsecaseFuture<'a, crate::domain::usecases::catalog::image::ImageView> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_UPDATE])
                .await?;

            let tag = "application/catalog/image/sku/update";
            let Some(alt_text) = alt_text else {
                let image = self
                    .sku_images
                    .find_by_id(context, None, image_id)
                    .await
                    .map_err(|error| {
                        self.log_repository_error(context, tag, &error);
                        UsecaseError::Repository(error)
                    })?
                    .ok_or(UsecaseError::Repository(
                        RepositoryError::ProductSkuImageNotFound,
                    ))?;
                let url = self
                    .url_of(context, tag, ObjectScope::ProductImage, &image.object_key)
                    .await;
                return Ok(sku_image_view(image, url));
            };

            self.validate_alt_text(context, tag, &alt_text)?;

            let image = self
                .sku_images
                .update_alt_text(context, None, image_id, alt_text, context.actor_id())
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            let meta = Meta::from([("image_id".into(), image.id.into())]);
            self.logger
                .info(context, tag, "SKU image updated", Some(&meta));

            let url = self
                .url_of(context, tag, ObjectScope::ProductImage, &image.object_key)
                .await;
            Ok(sku_image_view(image, url))
        })
    }

    fn reorder_sku_images<'a>(
        &'a self,
        context: &'a AppContext,
        sku_id: i64,
        ordered_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, Vec<crate::domain::usecases::catalog::image::ImageView>> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_UPDATE])
                .await?;

            let tag = "application/catalog/image/sku/reorder";
            let rows = self
                .sku_images
                .reorder(context, None, sku_id, ordered_ids, context.actor_id())
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            let meta = Meta::from([("sku_id".into(), sku_id.into())]);
            self.logger
                .info(context, tag, "SKU gallery reordered", Some(&meta));

            let mut views = Vec::with_capacity(rows.len());
            for row in rows {
                let url = self
                    .url_of(context, tag, ObjectScope::ProductImage, &row.object_key)
                    .await;
                views.push(sku_image_view(row, url));
            }
            Ok(views)
        })
    }

    fn remove_sku_image<'a>(
        &'a self,
        context: &'a AppContext,
        image_id: i64,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            self.permission_guard
                .require(context, &[SKU_UPDATE])
                .await?;

            let tag = "application/catalog/image/sku/remove";
            let sku_id = self
                .sku_images
                .find_by_id(context, None, image_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?
                .ok_or(UsecaseError::Repository(
                    RepositoryError::ProductSkuImageNotFound,
                ))?
                .sku_id;

            let object_key = self
                .sku_images
                .delete(context, None, image_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;

            let remaining = self
                .sku_images
                .list_by_sku(context, None, sku_id)
                .await
                .map_err(|error| {
                    self.log_repository_error(context, tag, &error);
                    UsecaseError::Repository(error)
                })?;
            let ordered: Vec<i64> = remaining.iter().map(|image| image.id).collect();
            if !ordered.is_empty() {
                self.sku_images
                    .reorder(context, None, sku_id, ordered, context.actor_id())
                    .await
                    .map_err(|error| {
                        self.log_repository_error(context, tag, &error);
                        UsecaseError::Repository(error)
                    })?;
            }

            self.purge(context, tag, ObjectScope::ProductImage, &[object_key])
                .await;

            let meta = Meta::from([
                ("sku_id".into(), sku_id.into()),
                ("image_id".into(), image_id.into()),
            ]);
            self.logger
                .warn(context, tag, "SKU image removed", Some(&meta));
            self.image_count_cache
                .remove(context, ImageScope::Sku, sku_id)
                .await;
            Ok(())
        })
    }

    fn sku_thumbnails<'a>(
        &'a self,
        context: &'a AppContext,
        sku_ids: Vec<i64>,
    ) -> UsecaseFuture<'a, HashMap<i64, String>> {
        Box::pin(async move {
            let tag = "application/catalog/image/sku/thumbnails";
            let mut thumbnails = HashMap::new();
            if !self.storage.configured() {
                return Ok(thumbnails);
            }

            for sku_id in sku_ids {
                let row = match self.sku_images.find_thumbnail(context, None, sku_id).await {
                    Ok(row) => row,
                    Err(error) => {
                        self.logger.warn(
                            context,
                            tag,
                            "a SKU thumbnail could not be read",
                            Some(&Meta::from([
                                ("sku_id".into(), sku_id.into()),
                                ("error_code".into(), error.code().into()),
                            ])),
                        );
                        None
                    }
                };
                if let Some(row) = row
                    && let Some(url) = self
                        .url_of(context, tag, ObjectScope::ProductImage, &row.object_key)
                        .await
                {
                    thumbnails.insert(sku_id, url);
                }
            }
            Ok(thumbnails)
        })
    }
}
