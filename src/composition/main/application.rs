use std::sync::Arc;

use crate::{
    application::{
        access::{ApiKeyManagement, PermissionManagement, RoleManagement, UserManagement},
        auth::{ApiKeyAuthentication, PasswordResetManagement, SessionUsecase},
        catalog::{
            CurrencyManagement, ImageManagement, PriceManagement, ProductCurrencyConversion,
            ProductManagement, SkuManagement, VariantManagement,
        },
        inventory::StockManagement,
        location::LocationManagement,
        misc::{AppContextCreator, RolePermissionGuard},
        profile::{
            AccountManagement, AvatarManagement, EmailVerificationManagement, OwnApiKeyManagement,
            PasswordChange,
        },
    },
    domain::{
        contracts::utility::{ApiKey, Logger, Password, Token},
        models::AppEnv,
        usecases::{
            access::{ManageApiKey, ManagePermission, ManageRole, ManageUser},
            auth::{ApiKeyAuth, PasswordReset, Session},
            catalog::{
                ChangeProductCurrency, ManageCurrency, ManagePrice, ManageProduct,
                ManageProductImage, ManageSku, ManageSkuImage, ManageVariant,
                ManageVariantSelection, RegenerateProductSkus,
            },
            inventory::{AdjustStock, GetStock, ListStock, RecordMovement},
            location::ManageLocation,
            misc::CreateAppContext,
            profile::{
                ChangePassword, ManageAccount, ManageAvatar, ManageEmailVerification,
                ManageOwnApiKey,
            },
            shared::PermissionGuard,
        },
    },
    infrastructure::utility::{
        BcryptPassword, HttpExchangeRateProvider, JwtToken, PgTransactor, Sha256ApiKey,
        UuidAppContextFactory,
    },
};

use super::infrastructure::Infrastructure;

/// Every usecase instance presentation depends on.
pub struct Application {
    pub create_app_context: Arc<dyn CreateAppContext>,
    pub session: Arc<dyn Session>,
    pub password_reset: Arc<dyn PasswordReset>,
    pub validate_api_key: Arc<dyn ApiKeyAuth>,

    pub manage_role: Arc<dyn ManageRole>,
    pub manage_permission: Arc<dyn ManagePermission>,
    pub manage_user: Arc<dyn ManageUser>,
    pub manage_api_key: Arc<dyn ManageApiKey>,

    pub manage_account: Arc<dyn ManageAccount>,
    pub manage_avatar: Arc<dyn ManageAvatar>,
    pub change_password: Arc<dyn ChangePassword>,
    pub manage_own_api_key: Arc<dyn ManageOwnApiKey>,
    pub manage_email_verification: Arc<dyn ManageEmailVerification>,

    pub manage_product: Arc<dyn ManageProduct>,
    pub manage_variant: Arc<dyn ManageVariant>,
    pub manage_variant_selection: Arc<dyn ManageVariantSelection>,
    pub manage_sku: Arc<dyn ManageSku>,
    pub manage_product_image: Arc<dyn ManageProductImage>,
    pub manage_sku_image: Arc<dyn ManageSkuImage>,
    pub regenerate_product_skus: Arc<dyn RegenerateProductSkus>,
    pub manage_price: Arc<dyn ManagePrice>,
    pub manage_currency: Arc<dyn ManageCurrency>,
    pub change_product_currency: Arc<dyn ChangeProductCurrency>,

    pub get_stock: Arc<dyn GetStock>,
    pub adjust_stock: Arc<dyn AdjustStock>,
    pub list_stock: Arc<dyn ListStock>,
    pub record_movement: Arc<dyn RecordMovement>,

    pub manage_location: Arc<dyn ManageLocation>,
}

pub fn build(infrastructure: Infrastructure, logger: Arc<dyn Logger>, env: &AppEnv) -> Application {
    let transactor = Arc::new(PgTransactor::new(infrastructure.pool.clone()));
    let password: Arc<dyn Password> = Arc::new(BcryptPassword::new(env.auth_bcrypt_cost));
    let token: Arc<dyn Token> = Arc::new(JwtToken::new(
        env.auth_access_secret.clone(),
        env.auth_access_ttl,
        env.auth_refresh_ttl,
    ));
    let api_key_generator: Arc<dyn ApiKey> = Arc::new(Sha256ApiKey::new());

    let permission_guard: Arc<dyn PermissionGuard> = Arc::new(RolePermissionGuard::new(
        infrastructure.permission_guard_cache.clone(),
        logger.clone(),
    ));

    let create_app_context: Arc<dyn CreateAppContext> = Arc::new(AppContextCreator::new(Arc::new(
        UuidAppContextFactory::new(),
    )));

    let session: Arc<dyn Session> = Arc::new(SessionUsecase::new(
        infrastructure.users.clone(),
        infrastructure.base_auths.clone(),
        infrastructure.roles.clone(),
        infrastructure.permission_guard_cache.clone(),
        password.clone(),
        token,
        logger.clone(),
    ));

    let validate_api_key: Arc<dyn ApiKeyAuth> = Arc::new(ApiKeyAuthentication::new(
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        api_key_generator.clone(),
        logger.clone(),
    ));

    let password_reset: Arc<dyn PasswordReset> = Arc::new(PasswordResetManagement::new(
        infrastructure.base_auths.clone(),
        infrastructure.password_resets.clone(),
        infrastructure.password_reset_cache.clone(),
        infrastructure.password_reset_mailer.clone(),
        infrastructure.otp.clone(),
        password.clone(),
        infrastructure.auth_validator.clone(),
        infrastructure.email_verification_validator.clone(),
        logger.clone(),
        env.password_reset_otp_expiry,
        env.password_reset_otp_resend_after,
    ));

    let manage_role: Arc<dyn ManageRole> = Arc::new(RoleManagement::new(
        infrastructure.roles.clone(),
        infrastructure.permission_guard_cache.clone(),
        infrastructure.permissions.clone(),
        permission_guard.clone(),
        infrastructure.role_validator.clone(),
        logger.clone(),
    ));

    let manage_permission: Arc<dyn ManagePermission> = Arc::new(PermissionManagement::new(
        infrastructure.permissions.clone(),
        permission_guard.clone(),
        logger.clone(),
    ));

    let manage_user: Arc<dyn ManageUser> = Arc::new(UserManagement::new(
        infrastructure.users.clone(),
        infrastructure.base_auths.clone(),
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        transactor.clone(),
        permission_guard.clone(),
        infrastructure.auth_validator.clone(),
        infrastructure.user_validator.clone(),
        password.clone(),
        logger.clone(),
    ));

    let manage_api_key: Arc<dyn ManageApiKey> = Arc::new(ApiKeyManagement::new(
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        api_key_generator.clone(),
        infrastructure.api_key_validator.clone(),
        permission_guard.clone(),
        logger.clone(),
    ));

    let manage_avatar: Arc<dyn ManageAvatar> = Arc::new(AvatarManagement::new(
        infrastructure.users.clone(),
        infrastructure.object_storage.clone(),
        logger.clone(),
    ));

    let manage_account: Arc<dyn ManageAccount> = Arc::new(AccountManagement::new(
        infrastructure.users.clone(),
        infrastructure.base_auths.clone(),
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        infrastructure.email_verifications.clone(),
        infrastructure.email_verification_cache.clone(),
        infrastructure.password_resets.clone(),
        infrastructure.password_reset_cache.clone(),
        infrastructure.object_storage.clone(),
        infrastructure.user_validator.clone(),
        infrastructure.auth_validator.clone(),
        logger.clone(),
    ));

    let manage_email_verification: Arc<dyn ManageEmailVerification> =
        Arc::new(EmailVerificationManagement::new(
            infrastructure.base_auths.clone(),
            infrastructure.email_verifications.clone(),
            infrastructure.email_verification_mailer.clone(),
            infrastructure.otp.clone(),
            infrastructure.email_verification_cache.clone(),
            infrastructure.email_verification_validator.clone(),
            logger.clone(),
            env.email_verif_otp_expiry,
            env.email_verif_otp_resend_after,
        ));

    let change_password: Arc<dyn ChangePassword> = Arc::new(PasswordChange::new(
        infrastructure.base_auths.clone(),
        infrastructure.auth_validator.clone(),
        password,
        logger.clone(),
    ));

    let manage_own_api_key: Arc<dyn ManageOwnApiKey> = Arc::new(OwnApiKeyManagement::new(
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        api_key_generator,
        infrastructure.api_key_validator.clone(),
        logger.clone(),
    ));

    let manage_product: Arc<dyn ManageProduct> = Arc::new(ProductManagement::new(
        infrastructure.products.clone(),
        infrastructure.product_images.clone(),
        infrastructure.sku_images.clone(),
        infrastructure.object_storage.clone(),
        permission_guard.clone(),
        infrastructure.product_validator.clone(),
        logger.clone(),
    ));

    let variants = Arc::new(VariantManagement::new(
        infrastructure.skus.clone(),
        infrastructure.sku_images.clone(),
        infrastructure.object_storage.clone(),
        infrastructure.variants.clone(),
        infrastructure.selections.clone(),
        permission_guard.clone(),
        logger.clone(),
    ));
    let manage_variant: Arc<dyn ManageVariant> = variants.clone();
    let manage_variant_selection: Arc<dyn ManageVariantSelection> = variants;

    let skus = Arc::new(SkuManagement::new(
        infrastructure.products.clone(),
        infrastructure.product_validator.clone(),
        infrastructure.skus.clone(),
        infrastructure.sku_images.clone(),
        infrastructure.object_storage.clone(),
        infrastructure.variants.clone(),
        infrastructure.selections.clone(),
        infrastructure.inventories.clone(),
        transactor.clone(),
        permission_guard.clone(),
        logger.clone(),
    ));
    let manage_sku: Arc<dyn ManageSku> = skus.clone();
    let regenerate_product_skus: Arc<dyn RegenerateProductSkus> = skus;

    let images = Arc::new(ImageManagement::new(
        infrastructure.image_count_cache.clone(),
        infrastructure.products.clone(),
        infrastructure.product_images.clone(),
        infrastructure.skus.clone(),
        infrastructure.sku_images.clone(),
        infrastructure.object_storage.clone(),
        permission_guard.clone(),
        infrastructure.product_validator.clone(),
        logger.clone(),
    ));
    let manage_product_image: Arc<dyn ManageProductImage> = images.clone();
    let manage_sku_image: Arc<dyn ManageSkuImage> = images;

    let manage_price: Arc<dyn ManagePrice> = Arc::new(PriceManagement::new(
        infrastructure.prices.clone(),
        permission_guard.clone(),
        logger.clone(),
    ));

    let exchange_rates = Arc::new(HttpExchangeRateProvider::new(logger.clone()));
    let manage_currency: Arc<dyn ManageCurrency> = Arc::new(CurrencyManagement::new(
        exchange_rates.clone(),
        logger.clone(),
    ));
    let change_product_currency: Arc<dyn ChangeProductCurrency> =
        Arc::new(ProductCurrencyConversion::new(
            infrastructure.products.clone(),
            infrastructure.prices.clone(),
            exchange_rates,
            transactor.clone(),
            permission_guard.clone(),
            logger.clone(),
        ));

    let stock = Arc::new(StockManagement::new(
        infrastructure.inventories.clone(),
        infrastructure.movements.clone(),
        transactor,
        permission_guard.clone(),
        logger.clone(),
    ));

    let get_stock: Arc<dyn GetStock> = stock.clone();
    let adjust_stock: Arc<dyn AdjustStock> = stock.clone();
    let list_stock: Arc<dyn ListStock> = stock.clone();
    let record_movement: Arc<dyn RecordMovement> = stock;

    let manage_location: Arc<dyn ManageLocation> = Arc::new(LocationManagement::new(
        infrastructure.locations.clone(),
        permission_guard,
        infrastructure.location_validator.clone(),
        logger,
    ));

    Application {
        create_app_context,
        session,
        password_reset,
        validate_api_key,
        manage_role,
        manage_permission,
        manage_user,
        manage_api_key,
        manage_account,
        manage_avatar,
        change_password,
        manage_own_api_key,
        manage_email_verification,
        manage_product,
        manage_variant,
        manage_variant_selection,
        manage_sku,
        manage_product_image,
        manage_sku_image,
        regenerate_product_skus,
        manage_price,
        manage_currency,
        change_product_currency,
        get_stock,
        adjust_stock,
        list_stock,
        record_movement,
        manage_location,
    }
}
