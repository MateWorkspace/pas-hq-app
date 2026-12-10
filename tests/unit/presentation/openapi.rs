use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::Value;
use tower::ServiceExt;

fn operations(document: &Value) -> Vec<String> {
    let paths = document["paths"].as_object().expect("paths object");
    let mut operations = Vec::new();
    for (path, item) in paths {
        let item = item.as_object().expect("path item");
        for method in item.keys() {
            if matches!(
                method.as_str(),
                "get" | "post" | "put" | "patch" | "delete" | "head" | "options"
            ) {
                operations.push(format!("{} {path}", method.to_uppercase()));
            }
        }
    }
    operations.sort();
    operations
}

#[tokio::test]
async fn the_public_spec_covers_every_operation() {
    let response = super::router::stub_app()
        .oneshot(
            Request::builder()
                .uri("/v1/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("the router answers");

    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the body is readable");
    let document: Value = serde_json::from_slice(&bytes).expect("the spec is JSON");

    let operations = operations(&document);
    assert_eq!(operations.len(), 87, "operation count: {operations:#?}");

    for expected in [
        "GET /v1/version",
        "POST /v1/auth/sign-in",
        "POST /v1/auth/refresh",
        "GET /v1/auth/me",
        "POST /v1/auth/password-reset",
        "POST /v1/auth/password-reset/resend",
        "POST /v1/auth/password-reset/verify",
        "POST /v1/auth/password-reset/complete",
        "GET /v1/profile",
        "PATCH /v1/profile",
        "PUT /v1/profile/password",
        "PUT /v1/profile/avatar",
        "DELETE /v1/profile/avatar",
        "GET /v1/profile/api-keys",
        "POST /v1/profile/api-keys",
        "PATCH /v1/profile/api-keys/{id}",
        "DELETE /v1/profile/api-keys/{id}",
        "POST /v1/profile/api-keys/{id}/rotate",
        "POST /v1/profile/email/verification",
        "POST /v1/profile/email/verification/verify",
        "GET /v1/roles",
        "POST /v1/roles",
        "PATCH /v1/roles/{id}",
        "DELETE /v1/roles/{id}",
        "GET /v1/roles/{id}/permissions",
        "POST /v1/roles/{id}/permissions",
        "DELETE /v1/roles/{id}/permissions/{permission_id}",
        "GET /v1/permissions",
        "GET /v1/permissions/grouped",
        "GET /v1/users",
        "POST /v1/users",
        "GET /v1/users/{id}",
        "PATCH /v1/users/{id}",
        "DELETE /v1/users/{id}",
        "PUT /v1/users/{id}/password",
        "GET /v1/users/{id}/api-keys",
        "GET /v1/api-keys",
        "POST /v1/api-keys",
        "PATCH /v1/api-keys/{id}",
        "DELETE /v1/api-keys/{id}",
        "POST /v1/api-keys/{id}/rotate",
        "GET /v1/products",
        "POST /v1/products",
        "GET /v1/products/{id}",
        "PATCH /v1/products/{id}",
        "DELETE /v1/products/{id}",
        "PATCH /v1/products/{id}/currency",
        "GET /v1/products/{id}/variants",
        "POST /v1/variants",
        "PATCH /v1/variants/{id}",
        "DELETE /v1/variants/{id}",
        "GET /v1/variants/{id}/selections",
        "POST /v1/selections",
        "PATCH /v1/selections/{id}",
        "DELETE /v1/selections/{id}",
        "GET /v1/products/{id}/skus",
        "POST /v1/products/{id}/skus/regenerate",
        "PATCH /v1/skus/{id}",
        "DELETE /v1/skus/{id}",
        "GET /v1/skus/{id}/prices",
        "POST /v1/prices",
        "DELETE /v1/prices",
        "GET /v1/prices/effective",
        "GET /v1/currencies",
        "GET /v1/currencies/rate",
        "GET /v1/products/{id}/images",
        "POST /v1/products/{id}/images",
        "PUT /v1/products/{id}/images/order",
        "PATCH /v1/product-images/{id}",
        "DELETE /v1/product-images/{id}",
        "GET /v1/skus/{id}/images",
        "POST /v1/skus/{id}/images",
        "PUT /v1/skus/{id}/images/order",
        "PATCH /v1/sku-images/{id}",
        "DELETE /v1/sku-images/{id}",
        "POST /v1/stock/adjustments",
        "POST /v1/stock/transfers",
        "GET /v1/stock/by-location/{id}",
        "GET /v1/stock/by-sku/{id}",
        "GET /v1/stock/movements/by-sku/{id}",
        "GET /v1/stock/movements/by-location/{id}",
        "GET /v1/locations",
        "POST /v1/locations",
        "GET /v1/locations/{id}",
        "PATCH /v1/locations/{id}",
        "DELETE /v1/locations/{id}",
        "POST /v1/locations/{id}/deactivate",
    ] {
        assert!(
            operations.iter().any(|operation| operation == expected),
            "missing {expected}"
        );
    }

    assert_eq!(document["tags"].as_array().expect("tags").len(), 14);
    assert!(document["components"]["securitySchemes"]["bearer"].is_object());
    assert!(document["components"]["securitySchemes"]["apiKey"].is_object());
    assert_eq!(
        document["servers"][0]["url"],
        "https://api.example.test/api"
    );

    for schema in [
        "ErrorResponse",
        "PageResponse",
        "AuditResponse",
        "ProductResponse",
        "ProductListResponse",
        "SignInRequest",
        "SessionResponse",
        "ImageUploadRequest",
        "AvatarUploadRequest",
        "UpdateProductRequest",
        "CreateLocationRequest",
    ] {
        assert!(
            document["components"]["schemas"][schema].is_object(),
            "missing schema {schema}"
        );
    }

    assert!(
        document["paths"]["/v1/auth/sign-in"]["post"]
            .get("security")
            .is_none(),
        "sign-in must remain public"
    );
    assert!(
        document["paths"]["/v1/products"]["get"]["security"]
            .as_array()
            .is_some_and(|security| security.len() == 2),
        "protected operations must offer both credential schemes"
    );
    assert_eq!(
        document["paths"]["/v1/products/{id}/images"]["post"]["requestBody"]["content"]["multipart/form-data"]
            ["schema"]["$ref"],
        "#/components/schemas/ImageUploadRequest"
    );

    for (path, method, name, location) in [
        ("/v1/products/{id}/skus/regenerate", "post", "id", "path"),
        (
            "/v1/products/{id}/skus/regenerate",
            "post",
            "dry_run",
            "query",
        ),
        ("/v1/prices", "delete", "sku_id", "query"),
        ("/v1/prices", "delete", "location_id", "query"),
        ("/v1/locations", "get", "limit", "query"),
        ("/v1/locations", "get", "offset", "query"),
    ] {
        let parameter = document["paths"][path][method]["parameters"]
            .as_array()
            .and_then(|parameters| {
                parameters
                    .iter()
                    .find(|parameter| parameter["name"] == name)
            })
            .unwrap_or_else(|| panic!("{method} {path} lacks parameter {name}"));
        assert_eq!(
            parameter["in"], location,
            "{method} {path} {name} must be in {location}"
        );
    }

    for (path, method, name, required) in [
        ("/v1/locations", "get", "limit", false),
        ("/v1/locations", "get", "offset", false),
        ("/v1/locations", "get", "name_contains", false),
        (
            "/v1/products/{id}/skus/regenerate",
            "post",
            "dry_run",
            false,
        ),
        ("/v1/prices", "delete", "sku_id", true),
        ("/v1/prices", "delete", "location_id", false),
    ] {
        let parameter = document["paths"][path][method]["parameters"]
            .as_array()
            .and_then(|parameters| {
                parameters
                    .iter()
                    .find(|parameter| parameter["name"] == name)
            })
            .unwrap_or_else(|| panic!("{method} {path} lacks parameter {name}"));
        assert_eq!(
            parameter["required"], required,
            "{method} {path} {name} required mismatch"
        );
    }

    for (path, item) in document["paths"].as_object().expect("paths") {
        for (method, operation) in item.as_object().expect("path item") {
            if !matches!(method.as_str(), "get" | "post" | "put" | "patch" | "delete") {
                continue;
            }
            assert!(
                operation["operationId"]
                    .as_str()
                    .is_some_and(|value| !value.is_empty()),
                "{method} {path} lacks an operationId"
            );
            assert!(
                operation["summary"]
                    .as_str()
                    .is_some_and(|value| !value.is_empty()),
                "{method} {path} lacks a summary"
            );
            assert!(
                operation["tags"]
                    .as_array()
                    .is_some_and(|tags| !tags.is_empty()),
                "{method} {path} lacks a tag"
            );
            assert!(
                operation["responses"]
                    .as_object()
                    .is_some_and(|responses| !responses.is_empty()),
                "{method} {path} lacks responses"
            );
        }
    }
}

#[tokio::test]
async fn the_spec_endpoint_is_public() {
    let response = super::router::stub_app()
        .oneshot(
            Request::builder()
                .uri("/v1/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("the router answers");

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_disallowed_origin_gets_no_cors_header() {
    let response = super::router::stub_app()
        .oneshot(
            Request::builder()
                .uri("/v1/version")
                .header("origin", "https://evil.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("the router answers");

    assert!(
        response
            .headers()
            .get("access-control-allow-origin")
            .is_none()
    );
}

#[tokio::test]
async fn the_docs_origin_preflight_is_answered() {
    let response = super::router::stub_app()
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/v1/products")
                .header("origin", "http://localhost:12836")
                .header("access-control-request-method", "GET")
                .header("access-control-request-headers", "authorization")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("the router answers");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("access-control-allow-origin")
            .expect("allow origin"),
        "http://localhost:12836"
    );
}
