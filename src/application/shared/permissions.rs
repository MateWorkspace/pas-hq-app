/// Stable permission slugs required by application operations.
///
/// Call sites pass these during the guard check, and seed data assigns them to
/// roles. Keeping them here prevents the two from drifting apart.
pub(crate) const ROLE_CREATE: &str = "role:create";
pub(crate) const ROLE_UPDATE: &str = "role:update";
pub(crate) const ROLE_DELETE: &str = "role:delete";
pub(crate) const ROLE_LIST: &str = "role:list";
pub(crate) const ROLE_GRANT: &str = "role:grant";

pub(crate) const PERMISSION_LIST: &str = "permission:list";

pub(crate) const USER_CREATE: &str = "user:create";
pub(crate) const USER_UPDATE: &str = "user:update";
pub(crate) const USER_DELETE: &str = "user:delete";
pub(crate) const USER_LIST: &str = "user:list";
pub(crate) const USER_GET: &str = "user:get";
pub(crate) const USER_RESET_PASSWORD: &str = "user:reset_password";

pub(crate) const PRODUCT_CREATE: &str = "product:create";
pub(crate) const PRODUCT_UPDATE: &str = "product:update";
pub(crate) const PRODUCT_DELETE: &str = "product:delete";
pub(crate) const PRODUCT_LIST: &str = "product:list";
pub(crate) const PRODUCT_GET: &str = "product:get";

pub(crate) const VARIANT_MANAGE: &str = "variant:manage";
pub(crate) const SELECTION_MANAGE: &str = "selection:manage";

pub(crate) const SKU_UPDATE: &str = "sku:update";
pub(crate) const SKU_DELETE: &str = "sku:delete";
pub(crate) const SKU_REGENERATE: &str = "sku:regenerate";
pub(crate) const SKU_LIST: &str = "sku:list";

pub(crate) const PRICE_SET: &str = "price:set";
pub(crate) const PRICE_REMOVE: &str = "price:remove";
pub(crate) const PRICE_LIST: &str = "price:list";

pub(crate) const STOCK_ADJUST: &str = "stock:adjust";
pub(crate) const STOCK_LIST: &str = "stock:list";
pub(crate) const MOVEMENT_TRANSFER: &str = "movement:transfer";
pub(crate) const MOVEMENT_LIST: &str = "movement:list";

pub(crate) const APIKEY_LIST: &str = "apikey:list";
pub(crate) const APIKEY_CREATE: &str = "apikey:create";
pub(crate) const APIKEY_ROTATE: &str = "apikey:rotate";
pub(crate) const APIKEY_UPDATE: &str = "apikey:update";
pub(crate) const APIKEY_DELETE: &str = "apikey:delete";

pub(crate) const LOCATION_CREATE: &str = "location:create";
pub(crate) const LOCATION_UPDATE: &str = "location:update";
pub(crate) const LOCATION_DELETE: &str = "location:delete";
pub(crate) const LOCATION_LIST: &str = "location:list";
pub(crate) const LOCATION_GET: &str = "location:get";

pub(crate) const USER_GROUP: &[&str] = &[
    USER_CREATE,
    USER_DELETE,
    USER_GET,
    USER_LIST,
    USER_RESET_PASSWORD,
    USER_UPDATE,
];
pub(crate) const ROLE_GROUP: &[&str] =
    &[ROLE_CREATE, ROLE_DELETE, ROLE_GRANT, ROLE_LIST, ROLE_UPDATE];
pub(crate) const PERMISSION_GROUP: &[&str] = &[PERMISSION_LIST];
pub(crate) const APIKEY_GROUP: &[&str] = &[
    APIKEY_CREATE,
    APIKEY_DELETE,
    APIKEY_LIST,
    APIKEY_ROTATE,
    APIKEY_UPDATE,
];
pub(crate) const PRODUCT_GROUP: &[&str] = &[
    PRODUCT_CREATE,
    PRODUCT_DELETE,
    PRODUCT_GET,
    PRODUCT_LIST,
    PRODUCT_UPDATE,
];
pub(crate) const SKU_GROUP: &[&str] = &[SKU_DELETE, SKU_LIST, SKU_REGENERATE, SKU_UPDATE];
pub(crate) const VARIANT_GROUP: &[&str] = &[VARIANT_MANAGE];
pub(crate) const SELECTION_GROUP: &[&str] = &[SELECTION_MANAGE];
pub(crate) const PRICE_GROUP: &[&str] = &[PRICE_LIST, PRICE_REMOVE, PRICE_SET];
pub(crate) const STOCK_GROUP: &[&str] = &[STOCK_ADJUST, STOCK_LIST];
pub(crate) const MOVEMENT_GROUP: &[&str] = &[MOVEMENT_LIST, MOVEMENT_TRANSFER];
pub(crate) const LOCATION_GROUP: &[&str] = &[
    LOCATION_CREATE,
    LOCATION_DELETE,
    LOCATION_GET,
    LOCATION_LIST,
    LOCATION_UPDATE,
];

/// Resource keys, display labels, and ordered slugs for the compiled catalog.
pub(crate) const PERMISSION_GROUPS: &[(&str, &str, &[&str])] = &[
    ("user", "User", USER_GROUP),
    ("role", "Role", ROLE_GROUP),
    ("permission", "Permission", PERMISSION_GROUP),
    ("apikey", "API key", APIKEY_GROUP),
    ("product", "Product", PRODUCT_GROUP),
    ("sku", "SKU", SKU_GROUP),
    ("variant", "Variant", VARIANT_GROUP),
    ("selection", "Selection", SELECTION_GROUP),
    ("price", "Price", PRICE_GROUP),
    ("stock", "Stock", STOCK_GROUP),
    ("movement", "Movement", MOVEMENT_GROUP),
    ("location", "Location", LOCATION_GROUP),
];
