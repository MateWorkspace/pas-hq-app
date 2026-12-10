//! The generated OpenAPI document.
//!
//! The document is assembled from the handler annotations; this module owns only the
//! shared pieces: tags, the two credential schemes, and the runtime server URL.
//! The application serves the document and nothing else — the dashboard renders it.

use utoipa::{
    OpenApi,
    openapi::{
        Components, Info, OpenApi as OpenApiDocument, Server,
        security::{ApiKey, ApiKeyValue, Http, HttpAuthScheme, SecurityScheme},
    },
};

use crate::domain::models::AppInfo;

/// Shared components every path refers to.
#[derive(OpenApi)]
#[openapi(
    tags(
        (name = "Version", description = "Build metadata for the running API."),
        (name = "Auth", description = "Sign-in, token refresh, and password recovery."),
        (name = "Profile", description = "The signed-in caller's own account, avatar, API keys, and email verification."),
        (name = "Roles", description = "Roles and their permission grants."),
        (name = "Permissions", description = "The read-only permission catalog."),
        (name = "Users", description = "User accounts and their credentials."),
        (name = "API keys", description = "Long-lived credentials for scripts and integrations."),
        (name = "Products", description = "Product models, their galleries, and currency."),
        (name = "Variants", description = "Variant dimensions and their selectable options."),
        (name = "SKUs", description = "Generated sellable combinations and their galleries."),
        (name = "Prices", description = "Global amounts and per-site overrides."),
        (name = "Currencies", description = "Supported currencies and reference exchange rates."),
        (name = "Stock", description = "Current balances and the append-only movement ledger."),
        (name = "Locations", description = "Stores and warehouses that hold stock.")
    ),
    components(schemas(
        crate::presentation::http::dto::response::error::ErrorResponse,
        crate::presentation::http::dto::response::page::PageResponse,
        crate::presentation::http::dto::response::model::AuditResponse
    ))
)]
struct ApiDoc;

/// Build the document with the deployment's version and public gateway URL.
pub fn document(app_info: &AppInfo, public_api_base_url: &str) -> OpenApiDocument {
    let mut document = ApiDoc::openapi();
    document.info = Info::new("PAS HQ API", app_info.version);
    document.info.description = Some(
        "The PAS HQ point-of-sale and inventory API.\n\n\
         Protected endpoints accept either a bearer access token or a `pas-…` API key. \
         Permissions are data: each operation names the grant it requires, and the \
         backend resolves the caller's role on every request.\n\n\
         Money is an exact decimal string, never a JSON number. Lists use \
         `limit`/`offset` and return `{ data, page }`."
            .to_owned(),
    );

    let components = document.components.get_or_insert_with(Components::new);
    let mut bearer = Http::new(HttpAuthScheme::Bearer);
    bearer.bearer_format = Some("JWT".to_owned());
    bearer.description = Some(
        "Access token issued by POST /v1/auth/sign-in. Permissions are resolved from \
         the role on every request."
            .to_owned(),
    );
    let api_key = ApiKeyValue::with_description(
        "x-api-key",
        "A pas-… API key. It carries the owner's current role, exactly like a bearer token.",
    );
    components.add_security_scheme("bearer", SecurityScheme::Http(bearer));
    components.add_security_scheme("apiKey", SecurityScheme::ApiKey(ApiKey::Header(api_key)));

    if !public_api_base_url.is_empty() {
        document.servers = Some(vec![Server::new(public_api_base_url)]);
    }

    document
}

/// The tag names used by the handler annotations.
#[allow(dead_code)]
pub const TAGS: [&str; 14] = [
    "Version",
    "Auth",
    "Profile",
    "Roles",
    "Permissions",
    "Users",
    "API keys",
    "Products",
    "Variants",
    "SKUs",
    "Prices",
    "Currencies",
    "Stock",
    "Locations",
];
