use pas_hq_app::domain::{
    models::entity::{BaseAuth, User},
    usecases::access::user::UserDetail,
};
use pas_hq_app::presentation::http::dto::response::access::user_detail;

fn user() -> User {
    User {
        id: 7,
        role_id: 2,
        name: "Admin Biasa".into(),
        bio: "Keeps the shelves honest.".into(),
        avatar_path: None,
        is_active: true,
        suspended_until: None,
        created_at: chrono::DateTime::UNIX_EPOCH,
        updated_at: None,
        created_by: None,
        updated_by: None,
    }
}

fn credentials() -> BaseAuth {
    BaseAuth {
        id: 11,
        user_id: 7,
        username: "admin.biasa".into(),
        password_hash: "$2b$12$this-must-never-be-serialized".into(),
        email: Some("admin@example.test".into()),
        phone: Some("+628000000000".into()),
        is_email_verified: true,
        is_phone_verified: false,
        email_otp_hash: Some("otp-hash".into()),
        email_otp_session_id: Some("otp-session".into()),
        email_otp_expires_at: Some(chrono::DateTime::UNIX_EPOCH),
        email_otp_sent_at: Some(chrono::DateTime::UNIX_EPOCH),
        email_otp_attempts: 0,
        created_at: chrono::DateTime::UNIX_EPOCH,
        updated_at: None,
        created_by: None,
        updated_by: None,
    }
}

/// The detail endpoint answers with the identity and its credentials in one
/// response, so a detail view needs a single request.
#[test]
fn user_detail_carries_credentials_beside_the_identity() {
    let response = user_detail(UserDetail {
        user: user(),
        credentials: Some(credentials()),
    });

    assert_eq!(response.user.id, 7);
    assert_eq!(response.user.name, "Admin Biasa");

    let credentials = response.credentials.expect("credentials should be present");
    assert_eq!(credentials.username, "admin.biasa");
    assert_eq!(credentials.email.as_deref(), Some("admin@example.test"));
    assert_eq!(credentials.phone.as_deref(), Some("+628000000000"));
    assert!(credentials.is_email_verified);
    assert!(!credentials.is_phone_verified);
}

/// The password hash must not reach the wire.
///
/// Asserted on the serialized JSON rather than the struct, because the risk is a
/// future `#[derive(Serialize)]` on the entity leaking a field the response type
/// does not name.
#[test]
fn user_detail_never_serializes_the_password_hash() {
    let body = serde_json::to_string(&user_detail(UserDetail {
        user: user(),
        credentials: Some(credentials()),
    }))
    .expect("the response should serialize");

    assert!(
        !body.contains("password"),
        "body leaked a password field: {body}"
    );
    assert!(!body.contains("b$12$"), "body leaked the hash: {body}");
    assert!(body.contains("admin.biasa"));
}

/// A user without a credential record is a state the schema permits, so the
/// response reports the absence instead of failing the read.
#[test]
fn user_detail_reports_missing_credentials_as_null() {
    let body = serde_json::to_string(&user_detail(UserDetail {
        user: user(),
        credentials: None,
    }))
    .expect("the response should serialize");

    assert!(body.contains(r#""credentials":null"#), "got {body}");
}
