use std::sync::Arc;

use axum::Router;

use crate::{
    domain::models::{AppEnv, AppInfo},
    presentation::http::{Dependencies, HttpConfig, router},
};

use super::application::Application;

/// The assembled HTTP surface.
pub struct Presentation {
    pub http: Router,
}

pub fn build(application: &Application, app_info: AppInfo, env: &AppEnv) -> Presentation {
    Presentation {
        http: router(
            Dependencies {
                app_info,
                create_app_context: application.create_app_context.clone(),
                session: application.session.clone(),
                password_reset: application.password_reset.clone(),
                validate_api_key: application.validate_api_key.clone(),
                manage_role: application.manage_role.clone(),
                manage_permission: application.manage_permission.clone(),
                manage_user: application.manage_user.clone(),
                manage_api_key: application.manage_api_key.clone(),
                manage_account: application.manage_account.clone(),
                manage_avatar: application.manage_avatar.clone(),
                change_password: application.change_password.clone(),
                manage_own_api_key: application.manage_own_api_key.clone(),
                manage_email_verification: application.manage_email_verification.clone(),
                manage_product: application.manage_product.clone(),
                manage_variant: application.manage_variant.clone(),
                manage_variant_selection: application.manage_variant_selection.clone(),
                manage_sku: application.manage_sku.clone(),
                manage_product_image: application.manage_product_image.clone(),
                manage_sku_image: application.manage_sku_image.clone(),
                regenerate_product_skus: application.regenerate_product_skus.clone(),
                manage_price: application.manage_price.clone(),
                manage_currency: application.manage_currency.clone(),
                change_product_currency: application.change_product_currency.clone(),
                get_stock: application.get_stock.clone(),
                adjust_stock: application.adjust_stock.clone(),
                list_stock: application.list_stock.clone(),
                record_movement: application.record_movement.clone(),
                manage_location: application.manage_location.clone(),
            },
            HttpConfig {
                public_api_base_url: env.public_api_base_url.clone(),
                cors_origins: env.http_cors_origins.clone(),
            },
        ),
    }
}

#[allow(dead_code)]
fn _assert_send(_: Arc<Router>) {}
