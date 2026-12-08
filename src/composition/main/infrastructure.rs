use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    domain::{
        contracts::{
            caching::{ApiKeyClaimsCache, ImageCountCache},
            repository::{
                ApiKeyRepository, BaseAuthRepository, InventoryRepository, LocationRepository,
                PermissionRepository, PriceRepository, ProductImageRepository, ProductRepository,
                ProductSkuImageRepository, ProductSkuRepository, ProductVariantRepository,
                ProductVariantSelectionRepository, RolePermissionRepository, RoleRepository,
                StockMovementRepository, UserRepository,
            },
            storage::ObjectStorage,
            validator::{
                ApiKeyValidator, AuthValidator, LocationValidator, ProductValidator, RoleValidator,
                UserValidator,
            },
        },
        models::AppEnv,
    },
    infrastructure::{
        caching::{CachedApiKeyClaims, CachedImageCount},
        repository::{
            CachedRolePermission, PostgresApiKey, PostgresBaseAuth, PostgresInventory,
            PostgresLocation, PostgresPermission, PostgresPrice, PostgresProduct,
            PostgresProductImage, PostgresProductSku, PostgresProductSkuImage,
            PostgresProductVariant, PostgresProductVariantSelection, PostgresRole,
            PostgresRolePermission, PostgresStockMovement, PostgresUser,
        },
        storage::{DisabledObjectStorage, S3ObjectStorage},
        validator::{
            RegexApiKeyValidator, RegexAuthValidator, RegexLocationValidator,
            RegexProductValidator, RegexRoleValidator, RegexUserValidator,
        },
    },
};

use super::driver::Drivers;

/// Every concrete dependency the application layer consumes.
pub struct Infrastructure {
    pub pool: PgPool,
    pub permission_guard_cache: Arc<dyn RolePermissionRepository>,
    pub api_key_cache: Arc<dyn ApiKeyClaimsCache>,
    pub image_count_cache: Arc<dyn ImageCountCache>,

    pub roles: Arc<dyn RoleRepository>,
    pub permissions: Arc<dyn PermissionRepository>,
    pub users: Arc<dyn UserRepository>,
    pub base_auths: Arc<dyn BaseAuthRepository>,
    pub object_storage: Arc<dyn ObjectStorage>,
    pub api_keys: Arc<dyn ApiKeyRepository>,

    pub products: Arc<dyn ProductRepository>,
    pub product_images: Arc<dyn ProductImageRepository>,
    pub sku_images: Arc<dyn ProductSkuImageRepository>,
    pub variants: Arc<dyn ProductVariantRepository>,
    pub selections: Arc<dyn ProductVariantSelectionRepository>,
    pub skus: Arc<dyn ProductSkuRepository>,
    pub prices: Arc<dyn PriceRepository>,
    pub inventories: Arc<dyn InventoryRepository>,
    pub movements: Arc<dyn StockMovementRepository>,
    pub locations: Arc<dyn LocationRepository>,

    pub api_key_validator: Arc<dyn ApiKeyValidator>,
    pub auth_validator: Arc<dyn AuthValidator>,
    pub location_validator: Arc<dyn LocationValidator>,
    pub product_validator: Arc<dyn ProductValidator>,
    pub role_validator: Arc<dyn RoleValidator>,
    pub user_validator: Arc<dyn UserValidator>,
}

/// Compose every adapter over the driver's connections.
pub fn build(drivers: &Drivers, env: &AppEnv) -> Infrastructure {
    let logger = drivers.logger.clone();
    let pool: PgPool = drivers.pool.clone();

    // The cache backend was selected and opened by the driver; infra only uses it.
    let cache = drivers.cache.clone();

    // Auth and identity
    let roles: Arc<dyn RoleRepository> = Arc::new(PostgresRole::new(pool.clone(), logger.clone()));
    let permissions: Arc<dyn PermissionRepository> =
        Arc::new(PostgresPermission::new(pool.clone(), logger.clone()));
    let users: Arc<dyn UserRepository> = Arc::new(PostgresUser::new(pool.clone(), logger.clone()));
    let base_auths: Arc<dyn BaseAuthRepository> =
        Arc::new(PostgresBaseAuth::new(pool.clone(), logger.clone()));
    let api_keys: Arc<dyn ApiKeyRepository> =
        Arc::new(PostgresApiKey::new(pool.clone(), logger.clone()));

    let role_permissions: Arc<dyn RolePermissionRepository> = Arc::new(CachedRolePermission::new(
        Arc::new(PostgresRolePermission::new(pool.clone(), logger.clone())),
        cache.clone(),
    ));

    // The same backend as the other caches, at the individual TTL: a count is one
    // value per gallery, not a list.
    let image_count_cache: Arc<dyn ImageCountCache> =
        Arc::new(CachedImageCount::new(cache.clone(), logger.clone()));
    let api_key_cache: Arc<dyn ApiKeyClaimsCache> = Arc::new(CachedApiKeyClaims::new(
        cache,
        logger.clone(),
        env.auth_api_key_cache_ttl,
    ));

    // Catalog
    let products: Arc<dyn ProductRepository> =
        Arc::new(PostgresProduct::new(pool.clone(), logger.clone()));
    let product_images: Arc<dyn ProductImageRepository> =
        Arc::new(PostgresProductImage::new(pool.clone(), logger.clone()));
    let variants: Arc<dyn ProductVariantRepository> =
        Arc::new(PostgresProductVariant::new(pool.clone(), logger.clone()));
    let sku_images: Arc<dyn ProductSkuImageRepository> =
        Arc::new(PostgresProductSkuImage::new(pool.clone(), logger.clone()));
    let selections: Arc<dyn ProductVariantSelectionRepository> = Arc::new(
        PostgresProductVariantSelection::new(pool.clone(), logger.clone()),
    );
    let skus: Arc<dyn ProductSkuRepository> =
        Arc::new(PostgresProductSku::new(pool.clone(), logger.clone()));
    let prices: Arc<dyn PriceRepository> =
        Arc::new(PostgresPrice::new(pool.clone(), logger.clone()));

    // Inventory and sites
    let inventories: Arc<dyn InventoryRepository> =
        Arc::new(PostgresInventory::new(pool.clone(), logger.clone()));
    let movements: Arc<dyn StockMovementRepository> =
        Arc::new(PostgresStockMovement::new(pool.clone(), logger.clone()));
    let locations: Arc<dyn LocationRepository> =
        Arc::new(PostgresLocation::new(pool.clone(), logger.clone()));

    // Object storage is optional
    let object_storage: Arc<dyn ObjectStorage> = match &drivers.object_storage {
        Some(storage) => Arc::new(S3ObjectStorage::new(storage.clone(), env, logger.clone())),
        None => Arc::new(DisabledObjectStorage),
    };

    Infrastructure {
        pool,
        permission_guard_cache: role_permissions,
        api_key_cache,
        image_count_cache,
        roles,
        permissions,
        users,
        base_auths,
        object_storage,
        api_keys,
        products,
        product_images,
        sku_images,
        variants,
        selections,
        skus,
        prices,
        inventories,
        movements,
        locations,
        api_key_validator: Arc::new(RegexApiKeyValidator::new(logger.clone())),
        auth_validator: Arc::new(RegexAuthValidator::new(logger.clone())),
        location_validator: Arc::new(RegexLocationValidator::new(logger.clone())),
        product_validator: Arc::new(RegexProductValidator::new(logger.clone())),
        role_validator: Arc::new(RegexRoleValidator::new(logger.clone())),
        user_validator: Arc::new(RegexUserValidator::new(logger)),
    }
}
