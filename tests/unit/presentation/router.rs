use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use pas_hq_app::domain::usecases::PageSlice;
use pas_hq_app::{
    domain::{
        contracts::utility::Logger,
        models::{AccessClaims, AppContext, TokenError, UsecaseError},
        usecases::{
            UsecaseFuture,
            access::{
                ManageApiKey, ManagePermission, ManageRole, ManageUser, permission::PermissionGroup,
            },
            auth::{
                ApiKeyAuth, PasswordReset, RefreshInput, Session, SessionSnapshot, SessionTokens,
                SessionUser, SignInInput,
            },
            catalog::{
                ChangeCurrencyInput, ChangeProductCurrency, CurrencyChange, ExchangeRateRequest,
                ManageCurrency, ManagePrice, ManageProduct, ManageProductImage, ManageSku,
                ManageSkuImage, ManageVariant, ManageVariantSelection, RegenerateProductSkus,
            },
            inventory::{AdjustStock, GetStock, ListStock, RecordMovement},
            location::ManageLocation,
            misc::CreateAppContext,
            profile::{
                ChangePassword, ManageAccount, ManageAvatar, ManageEmailVerification,
                ManageOwnApiKey,
            },
        },
    },
    presentation::http::{Dependencies, HttpConfig, router},
};
use tower::ServiceExt;

struct StubContext {
    logger: Arc<dyn Logger>,
}

impl CreateAppContext for StubContext {
    fn create<'a>(
        &'a self,
        actor: Option<String>,
        trace_id: Option<uuid::Uuid>,
        claims: Option<AccessClaims>,
    ) -> UsecaseFuture<'a, AppContext> {
        let _ = &self.logger;
        Box::pin(async move {
            Ok(AppContext {
                actor,
                trace_id,
                execution_id: Some(uuid::Uuid::new_v4()),
                claims,
            })
        })
    }

    fn create_open<'a>(&'a self, trace_id: Option<uuid::Uuid>) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            Ok(AppContext {
                actor: Some("open".into()),
                trace_id,
                execution_id: Some(uuid::Uuid::new_v4()),
                claims: None,
            })
        })
    }

    fn create_system<'a>(&'a self, trace_id: Option<uuid::Uuid>) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            Ok(AppContext {
                actor: Some("system".into()),
                trace_id,
                execution_id: Some(uuid::Uuid::new_v4()),
                claims: None,
            })
        })
    }

    fn create_authenticated<'a>(
        &'a self,
        claims: AccessClaims,
        trace_id: Option<uuid::Uuid>,
    ) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            Ok(AppContext {
                actor: Some(claims.name.clone()),
                trace_id,
                execution_id: Some(uuid::Uuid::new_v4()),
                claims: Some(claims),
            })
        })
    }
}

struct StubSession;

impl Session for StubSession {
    fn sign_in<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: SignInInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        Box::pin(async {
            Err(UsecaseError::Repository(
                pas_hq_app::domain::models::RepositoryError::Unimplemented,
            ))
        })
    }

    fn validate_access<'a>(
        &'a self,
        _context: &'a AppContext,
        access_token: &'a str,
    ) -> UsecaseFuture<'a, AccessClaims> {
        let token = access_token.to_owned();
        Box::pin(async move {
            if token == "good-token" || token == "admin-token" {
                Ok(AccessClaims {
                    user_id: 1,
                    name: "Ada".into(),
                    role_id: 2,
                    role_name: "Administrator".into(),
                    role: "admin".into(),
                })
            } else {
                Err(UsecaseError::Token(TokenError::Invalid))
            }
        })
    }

    fn refresh<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: RefreshInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        Box::pin(async {
            Err(UsecaseError::Repository(
                pas_hq_app::domain::models::RepositoryError::Unimplemented,
            ))
        })
    }

    fn whoami<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, SessionSnapshot> {
        let claims = context.claims.clone();
        Box::pin(async move {
            let Some(claims) = claims else {
                return Err(UsecaseError::Unauthorized);
            };

            Ok(SessionSnapshot {
                user: SessionUser {
                    id: claims.user_id,
                    name: claims.name,
                    role_id: claims.role_id,
                    role_name: claims.role_name,
                    role: claims.role,
                },
                permissions: vec!["product:list".into(), "product:get".into()],
            })
        })
    }
}

macro_rules! stub_usecase {
    ($ty:ident) => {
        struct $ty;
    };
}

stub_usecase!(StubRole);
stub_usecase!(StubPermission);
stub_usecase!(StubUser);
stub_usecase!(StubAccount);
stub_usecase!(StubAvatar);
stub_usecase!(StubPassword);
stub_usecase!(StubProduct);
stub_usecase!(StubVariant);
stub_usecase!(StubSelection);
stub_usecase!(StubSku);
stub_usecase!(StubRegenerate);
stub_usecase!(StubProductImage);
stub_usecase!(StubSkuImage);
stub_usecase!(StubPrice);

struct StubCurrency;

impl ManageCurrency for StubCurrency {
    fn list<'a>(
        &'a self,
        _: &'a AppContext,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::models::Currency>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn rate<'a>(
        &'a self,
        _: &'a AppContext,
        _: ExchangeRateRequest,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::contracts::utility::ExchangeRate> {
        unreachable_repository()
    }
}

struct StubChangeCurrency;

impl ChangeProductCurrency for StubChangeCurrency {
    fn change_currency<'a>(
        &'a self,
        _: &'a AppContext,
        _: ChangeCurrencyInput,
    ) -> UsecaseFuture<'a, CurrencyChange> {
        unreachable_repository()
    }
}
stub_usecase!(StubStockRead);
stub_usecase!(StubStockAdjust);
stub_usecase!(StubStockList);
stub_usecase!(StubMovement);
stub_usecase!(StubLocation);
stub_usecase!(StubApiKeyAuth);
stub_usecase!(StubManageApiKey);
stub_usecase!(StubManageOwnApiKey);
stub_usecase!(StubEmailVerification);
stub_usecase!(StubPasswordReset);

/// List stubs return an empty page so query parsing is the only variable.
/// An empty page, for the list stubs whose result is now a `PageSlice`.
fn empty_page<'a, T: Send + 'a>() -> UsecaseFuture<'a, PageSlice<T>> {
    Box::pin(async { Ok(PageSlice::of(Vec::new())) })
}

fn unreachable_repository<'a, T: Send + 'a>() -> UsecaseFuture<'a, T> {
    Box::pin(async {
        Err(UsecaseError::Repository(
            pas_hq_app::domain::models::RepositoryError::Unimplemented,
        ))
    })
}

impl ManageRole for StubRole {
    fn create_role<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::role::CreateRole,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Role> {
        unreachable_repository()
    }
    fn update_role<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::role::UpdateRole,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Role> {
        unreachable_repository()
    }
    fn delete_role<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn list_roles<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::role::ListRoles,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::Role>> {
        empty_page()
    }
    fn get_role_permissions<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<String>> {
        unreachable_repository()
    }
    fn grant_permission<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::role::GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn revoke_permission<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::role::GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

impl ManagePermission for StubPermission {
    fn list_permissions<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::permission::ListPermissions,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::Permission>> {
        empty_page()
    }
    fn list_grouped_permissions<'a>(
        &'a self,
        _: &'a AppContext,
    ) -> UsecaseFuture<'a, Vec<PermissionGroup>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

impl ManageUser for StubUser {
    fn create_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::user::CreateUser,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::User> {
        unreachable_repository()
    }
    fn update_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::user::UpdateUser,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::User> {
        unreachable_repository()
    }
    fn delete_user<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn reset_password<'a>(
        &'a self,
        _: &'a AppContext,
        id: i64,
        new_password: String,
    ) -> UsecaseFuture<'a, ()> {
        assert_eq!(id, 42);
        assert_eq!(new_password, "NewExample1!");
        Box::pin(async { Ok(()) })
    }
    fn list_users<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::user::ListUsers,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::User>> {
        empty_page()
    }
    fn get_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::access::user::UserDetail> {
        unreachable_repository()
    }
}

impl ManageAccount for StubAccount {
    fn get_account<'a>(
        &'a self,
        _: &'a AppContext,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::profile::account::AccountDetail> {
        unreachable_repository()
    }
    fn update_account<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::profile::account::UpdateAccount,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::profile::account::AccountDetail> {
        unreachable_repository()
    }
}

impl ManageAvatar for StubAvatar {
    fn upload_avatar<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::profile::avatar::UploadAvatar,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::profile::avatar::AvatarResult> {
        unreachable_repository()
    }
    fn remove_avatar<'a>(&'a self, _: &'a AppContext) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn read_avatar_url<'a>(&'a self, _: &'a AppContext) -> UsecaseFuture<'a, Option<String>> {
        unreachable_repository()
    }
}

impl ChangePassword for StubPassword {
    fn change_password<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::profile::password::ChangePasswordInput,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

impl ManageProduct for StubProduct {
    fn create_product<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::product::CreateProduct,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Product> {
        unreachable_repository()
    }
    fn update_product<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::product::UpdateProduct,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Product> {
        unreachable_repository()
    }
    fn delete_product<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn list_products<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::product::ListProducts,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::Product>> {
        empty_page()
    }
    fn get_product<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Product> {
        unreachable_repository()
    }
}

impl ManageVariant for StubVariant {
    fn create_variant<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::variant::CreateVariant,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ProductVariant> {
        unreachable_repository()
    }
    fn update_variant<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::variant::UpdateVariant,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ProductVariant> {
        unreachable_repository()
    }
    fn delete_variant<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn list_variants<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::models::entity::ProductVariant>> {
        unreachable_repository()
    }
}

impl ManageVariantSelection for StubSelection {
    fn create_selection<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::variant::CreateSelection,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ProductVariantSelection> {
        unreachable_repository()
    }
    fn update_selection<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::variant::UpdateSelection,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ProductVariantSelection> {
        unreachable_repository()
    }
    fn delete_selection<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn list_selections<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::models::entity::ProductVariantSelection>> {
        unreachable_repository()
    }
}

impl ManageSku for StubSku {
    fn list_skus<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::models::entity::ProductSku>> {
        unreachable_repository()
    }
    fn set_sku_code<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::sku::SetSkuCode,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ProductSku> {
        unreachable_repository()
    }
    fn update_sku<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::sku::UpdateSku,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ProductSku> {
        unreachable_repository()
    }
    fn delete_sku<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

impl RegenerateProductSkus for StubRegenerate {
    fn regenerate_product_skus<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::sku::RegenerateProductSkusInput,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::catalog::sku::SkuRegenerationPlan> {
        unreachable_repository()
    }
}

impl ManageProductImage for StubProductImage {
    fn list_product_images<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::usecases::catalog::image::ImageView>> {
        unreachable_repository()
    }
    fn upload_product_image<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: pas_hq_app::domain::usecases::catalog::image::UploadImage,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::catalog::image::ImageView> {
        unreachable_repository()
    }
    fn update_product_image<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: Option<String>,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::catalog::image::ImageView> {
        unreachable_repository()
    }
    fn reorder_product_images<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: Vec<i64>,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::usecases::catalog::image::ImageView>> {
        unreachable_repository()
    }
    fn remove_product_image<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn product_covers<'a>(
        &'a self,
        _: &'a AppContext,
        _: Vec<i64>,
    ) -> UsecaseFuture<'a, std::collections::HashMap<i64, String>> {
        unreachable_repository()
    }
}

impl ManageSkuImage for StubSkuImage {
    fn list_sku_images<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::usecases::catalog::image::ImageView>> {
        unreachable_repository()
    }
    fn upload_sku_image<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: pas_hq_app::domain::usecases::catalog::image::UploadImage,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::catalog::image::ImageView> {
        unreachable_repository()
    }
    fn update_sku_image<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: Option<String>,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::catalog::image::ImageView> {
        unreachable_repository()
    }
    fn reorder_sku_images<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: Vec<i64>,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::usecases::catalog::image::ImageView>> {
        unreachable_repository()
    }
    fn remove_sku_image<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn sku_thumbnails<'a>(
        &'a self,
        _: &'a AppContext,
        _: Vec<i64>,
    ) -> UsecaseFuture<'a, std::collections::HashMap<i64, String>> {
        unreachable_repository()
    }
}

impl ManagePrice for StubPrice {
    fn set_price<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::price::SetPrice,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Price> {
        unreachable_repository()
    }
    fn remove_price<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::price::PriceKey,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn list_prices<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<pas_hq_app::domain::models::entity::Price>> {
        unreachable_repository()
    }
    fn get_effective_price<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::catalog::price::EffectivePriceRequest,
    ) -> UsecaseFuture<'a, Option<pas_hq_app::domain::models::entity::Price>> {
        unreachable_repository()
    }
}

impl GetStock for StubStockRead {
    fn get_stock<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::inventory::stock::StockKey,
    ) -> UsecaseFuture<'a, Option<pas_hq_app::domain::models::entity::Inventory>> {
        unreachable_repository()
    }
    fn list_stock_by_location<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::inventory::stock::StockByLocation,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::Inventory>> {
        unreachable_repository()
    }
    fn list_stock_by_sku<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::inventory::stock::StockBySku,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::Inventory>> {
        empty_page()
    }
}

impl AdjustStock for StubStockAdjust {
    fn adjust_stock<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::inventory::stock::AdjustStockInput,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Inventory> {
        unreachable_repository()
    }
}

impl ListStock for StubStockList {
    fn list_stock_movements_by_sku<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::inventory::stock::MovementBySku,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::StockMovement>> {
        empty_page()
    }
    fn list_stock_movements_by_location<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::inventory::stock::MovementByLocation,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::StockMovement>> {
        unreachable_repository()
    }
}

impl RecordMovement for StubMovement {
    fn transfer_stock<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::inventory::movement::TransferStock,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::StockMovement> {
        unreachable_repository()
    }
}

impl ManageLocation for StubLocation {
    fn create_location<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::location::manage::CreateLocation,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Location> {
        unreachable_repository()
    }
    fn update_location<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::location::manage::UpdateLocation,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Location> {
        unreachable_repository()
    }
    fn deactivate_location<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Location> {
        unreachable_repository()
    }
    fn delete_location<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
    fn list_locations<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::location::manage::ListLocations,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::Location>> {
        empty_page()
    }
    fn get_location<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::Location> {
        unreachable_repository()
    }
}

impl ApiKeyAuth for StubApiKeyAuth {
    fn validate_api_key<'a>(
        &'a self,
        _context: &'a AppContext,
        raw_key: &'a str,
    ) -> UsecaseFuture<'a, AccessClaims> {
        let key = raw_key.to_owned();
        Box::pin(async move {
            if key == "pas-valid" {
                Ok(AccessClaims {
                    user_id: 1,
                    name: "Ada".into(),
                    role_id: 2,
                    role_name: "Administrator".into(),
                    role: "admin".into(),
                })
            } else {
                Err(UsecaseError::Unauthorized)
            }
        })
    }
}

impl ManageApiKey for StubManageApiKey {
    fn list_api_keys<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::api_key::ListApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::ApiKey>> {
        unreachable_repository()
    }
    fn list_user_api_keys<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::api_key::ListUserApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::ApiKey>> {
        unreachable_repository()
    }
    fn create_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::api_key::CreateApiKey,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::auth::api_key::IssuedApiKey> {
        unreachable_repository()
    }
    fn rotate_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::auth::api_key::IssuedApiKey> {
        unreachable_repository()
    }
    fn set_api_key_active<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::access::api_key::SetApiKeyActive,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ApiKey> {
        unreachable_repository()
    }
    fn delete_api_key<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

impl ManageOwnApiKey for StubManageOwnApiKey {
    fn list_own_api_keys<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::Page,
    ) -> UsecaseFuture<'a, PageSlice<pas_hq_app::domain::models::entity::ApiKey>> {
        unreachable_repository()
    }
    fn create_own_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::profile::api_key::CreateOwnApiKey,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::auth::api_key::IssuedApiKey> {
        unreachable_repository()
    }
    fn rotate_own_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::auth::api_key::IssuedApiKey> {
        unreachable_repository()
    }
    fn set_own_api_key_active<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: bool,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::models::entity::ApiKey> {
        unreachable_repository()
    }
    fn delete_own_api_key<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

impl ManageEmailVerification for StubEmailVerification {
    fn send_email_verification<'a>(
        &'a self,
        _: &'a AppContext,
    ) -> UsecaseFuture<
        'a,
        pas_hq_app::domain::usecases::profile::email_verify::EmailVerificationChallenge,
    > {
        unreachable_repository()
    }

    fn verify_email<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::profile::email_verify::VerifyEmail,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

impl PasswordReset for StubPasswordReset {
    fn request_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::auth::password_reset::RequestPasswordReset,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::auth::password_reset::PasswordResetChallenge>
    {
        unreachable_repository()
    }

    fn resend_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::auth::password_reset::ResendPasswordReset,
    ) -> UsecaseFuture<'a, pas_hq_app::domain::usecases::auth::password_reset::PasswordResetChallenge>
    {
        unreachable_repository()
    }

    fn verify_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::auth::password_reset::VerifyPasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }

    fn complete_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: pas_hq_app::domain::usecases::auth::password_reset::CompletePasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

/// Build the test router with fixed build metadata.
pub(crate) fn stub_app() -> axum::Router {
    router(
        stub_dependencies(),
        HttpConfig {
            public_api_base_url: "https://api.example.test/api".to_owned(),
            cors_origins: vec!["http://localhost:12836".to_owned()],
        },
    )
}

pub(crate) fn stub_dependencies() -> Dependencies {
    let logger: Arc<dyn Logger> = Arc::new(
        pas_hq_app::infrastructure::utility::logger::WriterLogger::new(
            std::io::sink(),
            pas_hq_app::domain::models::logger::Format::Json,
            pas_hq_app::domain::models::logger::Level::None,
        ),
    );

    Dependencies {
        app_info: pas_hq_app::domain::models::AppInfo {
            name: "pas-hq-app",
            version: "0.1.0-test",
        },
        create_app_context: Arc::new(StubContext { logger }),
        session: Arc::new(StubSession),
        password_reset: Arc::new(StubPasswordReset),
        validate_api_key: Arc::new(StubApiKeyAuth),
        manage_api_key: Arc::new(StubManageApiKey),
        manage_own_api_key: Arc::new(StubManageOwnApiKey),
        manage_email_verification: Arc::new(StubEmailVerification),
        manage_role: Arc::new(StubRole),
        manage_permission: Arc::new(StubPermission),
        manage_user: Arc::new(StubUser),
        manage_account: Arc::new(StubAccount),
        manage_avatar: Arc::new(StubAvatar),
        change_password: Arc::new(StubPassword),
        manage_product: Arc::new(StubProduct),
        manage_variant: Arc::new(StubVariant),
        manage_variant_selection: Arc::new(StubSelection),
        manage_sku: Arc::new(StubSku),
        manage_product_image: Arc::new(StubProductImage),
        manage_sku_image: Arc::new(StubSkuImage),
        regenerate_product_skus: Arc::new(StubRegenerate),
        manage_price: Arc::new(StubPrice),
        manage_currency: Arc::new(StubCurrency),
        change_product_currency: Arc::new(StubChangeCurrency),
        get_stock: Arc::new(StubStockRead),
        adjust_stock: Arc::new(StubStockAdjust),
        list_stock: Arc::new(StubStockList),
        record_movement: Arc::new(StubMovement),
        manage_location: Arc::new(StubLocation),
    }
}

#[tokio::test]
async fn protected_route_without_token_is_unauthorized() {
    let app = stub_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/products")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn protected_route_with_invalid_token_is_unauthorized() {
    let app = stub_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/products")
                .header("authorization", "Bearer wrong-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_api_key_authenticates_a_protected_route() {
    let app = stub_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/products")
                .header("x-api-key", "pas-valid")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // The stub usecase lists nothing; reaching the handler proves authentication
    // succeeded, so this must not be 401.
    assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_invalid_api_key_is_unauthorized() {
    let app = stub_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/products")
                .header("x-api-key", "pas-wrong")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_bearer_token_takes_precedence_over_an_api_key() {
    let app = stub_app();

    // Bearer is valid and the API key is not: preferring bearer must succeed.
    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/products")
                .header("authorization", "Bearer good-token")
                .header("x-api-key", "pas-wrong")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn user_password_reset_requires_authentication() {
    let response = stub_app()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/v1/users/42/password")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"new_password":"NewExample1!"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn user_password_reset_accepts_only_the_new_password() {
    let app = stub_app();
    for (body, expected) in [
        (r#"{"new_password":"NewExample1!"}"#, StatusCode::NO_CONTENT),
        (
            r#"{"current_password":"OldExample1!","new_password":"NewExample1!"}"#,
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/v1/users/42/password")
                    .header("authorization", "Bearer good-token")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), expected);
    }
}

#[tokio::test]
async fn grouped_permissions_require_authentication() {
    let app = stub_app();
    let request = || Request::builder().uri("/v1/permissions/grouped");
    let anonymous = app
        .clone()
        .oneshot(request().body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

    let response = app
        .oneshot(
            request()
                .header("authorization", "Bearer good-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(body.as_ref(), br#"{"data":[]}"#);
}

#[tokio::test]
async fn permissions_catalog_does_not_accept_post() {
    let response = stub_app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/permissions")
                .header("authorization", "Bearer good-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn revoking_a_role_permission_reaches_the_usecase() {
    // The route carries two path parameters, and the handler previously declared
    // them as a tuple whose first half expected `{ id }`. Axum then failed to
    // decode the second segment — which carries `permission_id` — and answered
    // 400 before the handler ran, so revoking a permission never worked.
    //
    // The stub reports `UNIMPLEMENTED`, which surfaces as a 500. Any *rejected
    // path* would be a 400, so asserting on the status distinguishes "the request
    // reached the usecase" from "axum refused the path".
    let response = stub_app()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/v1/roles/2/permissions/28")
                .header("authorization", "Bearer good-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_ne!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "the path extractor rejected a route the router itself declares"
    );
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn unknown_field_in_body_is_rejected() {
    let app = stub_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/products")
                .header("authorization", "Bearer good-token")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"brand":"A","model":"B","manufacturer":"C","nope":1}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
