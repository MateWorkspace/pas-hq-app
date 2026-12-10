mod routes;

pub use routes::router;

pub mod dto;
pub(crate) mod handler;
pub(crate) mod middleware;
pub mod openapi;

use std::sync::Arc;

pub use crate::presentation::http::middleware::RequestContext;

/// HTTP-only settings that are not usecase dependencies.
pub struct HttpConfig {
    /// Public gateway base, used as the OpenAPI `servers` entry.
    pub public_api_base_url: String,
    /// Exact browser origins allowed to call the API, for the public docs page.
    pub cors_origins: Vec<String>,
}

/// Usecase dependencies supplied by composition.
pub struct Dependencies {
    /// Compiled service metadata, also served by `GET /v1/version`.
    pub app_info: crate::domain::models::AppInfo,
    pub create_app_context: Arc<dyn crate::domain::usecases::misc::CreateAppContext>,
    pub session: Arc<dyn crate::domain::usecases::auth::Session>,
    pub password_reset: Arc<dyn crate::domain::usecases::auth::PasswordReset>,
    pub validate_api_key: Arc<dyn crate::domain::usecases::auth::ApiKeyAuth>,

    pub manage_role: Arc<dyn crate::domain::usecases::access::ManageRole>,
    pub manage_permission: Arc<dyn crate::domain::usecases::access::ManagePermission>,
    pub manage_user: Arc<dyn crate::domain::usecases::access::ManageUser>,
    pub manage_api_key: Arc<dyn crate::domain::usecases::access::ManageApiKey>,

    pub manage_account: Arc<dyn crate::domain::usecases::profile::ManageAccount>,
    pub manage_avatar: Arc<dyn crate::domain::usecases::profile::ManageAvatar>,
    pub manage_own_api_key: Arc<dyn crate::domain::usecases::profile::ManageOwnApiKey>,
    pub manage_email_verification:
        Arc<dyn crate::domain::usecases::profile::ManageEmailVerification>,
    pub change_password: Arc<dyn crate::domain::usecases::profile::ChangePassword>,

    pub manage_product: Arc<dyn crate::domain::usecases::catalog::ManageProduct>,
    pub manage_variant: Arc<dyn crate::domain::usecases::catalog::ManageVariant>,
    pub manage_variant_selection: Arc<dyn crate::domain::usecases::catalog::ManageVariantSelection>,
    pub manage_sku: Arc<dyn crate::domain::usecases::catalog::ManageSku>,
    pub manage_product_image: Arc<dyn crate::domain::usecases::catalog::ManageProductImage>,
    pub manage_sku_image: Arc<dyn crate::domain::usecases::catalog::ManageSkuImage>,
    pub regenerate_product_skus: Arc<dyn crate::domain::usecases::catalog::RegenerateProductSkus>,
    pub manage_price: Arc<dyn crate::domain::usecases::catalog::ManagePrice>,
    pub manage_currency: Arc<dyn crate::domain::usecases::catalog::ManageCurrency>,
    pub change_product_currency: Arc<dyn crate::domain::usecases::catalog::ChangeProductCurrency>,

    pub get_stock: Arc<dyn crate::domain::usecases::inventory::GetStock>,
    pub adjust_stock: Arc<dyn crate::domain::usecases::inventory::AdjustStock>,
    pub list_stock: Arc<dyn crate::domain::usecases::inventory::ListStock>,
    pub record_movement: Arc<dyn crate::domain::usecases::inventory::RecordMovement>,

    pub manage_location: Arc<dyn crate::domain::usecases::location::ManageLocation>,
}
