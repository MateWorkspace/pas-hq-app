use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use chrono::{DateTime, Utc};
use pas_hq_app::{
    application::auth::PasswordResetManagement,
    domain::{
        contracts::{
            caching::{CacheFuture, PasswordResetCache, PasswordResetState},
            messaging::{PasswordResetMailer, PasswordResetMessagingFuture},
            repository::{
                RepositoryFuture,
                base_auth::{BaseAuthRepository, CreateArgs, SetEmailOtpArgs, UpdateArgs},
                password_reset::{CreateArgs as ResetCreateArgs, PasswordResetRepository},
            },
            utility::{DbExecutor, Logger, Password},
            validator::{AuthValidator, EmailVerificationValidator},
        },
        models::{
            AccessClaims, AppContext, PasswordError, PasswordResetError, RepositoryError,
            ValidatorError,
            entity::{BaseAuth, PasswordReset},
            logger::{Format, Level},
        },
        usecases::auth::password_reset::{
            CompletePasswordReset, PasswordReset as PasswordResetUsecase, RequestPasswordReset,
            ResendPasswordReset, VerifyPasswordReset,
        },
    },
    infrastructure::utility::{HmacSha256Otp, logger::WriterLogger},
};

struct FakeBaseAuth {
    state: Mutex<BaseAuth>,
}

impl FakeBaseAuth {
    fn new() -> Self {
        Self {
            state: Mutex::new(BaseAuth {
                id: 1,
                user_id: 7,
                username: "ada".into(),
                password_hash: "old".into(),
                email: Some("ada@example.test".into()),
                phone: None,
                is_email_verified: true,
                is_phone_verified: false,
                email_otp_hash: None,
                email_otp_session_id: None,
                email_otp_expires_at: None,
                email_otp_sent_at: None,
                email_otp_attempts: 0,
                created_at: Utc::now(),
                updated_at: None,
                created_by: None,
                updated_by: None,
            }),
        }
    }

    fn snapshot(&self) -> BaseAuth {
        self.state.lock().unwrap().clone()
    }

    fn find(&self) -> Option<BaseAuth> {
        Some(self.snapshot())
    }
}

impl BaseAuthRepository for FakeBaseAuth {
    fn create<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: CreateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn find_by_id<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        let auth = self.find();
        Box::pin(async move { Ok(auth) })
    }

    fn find_by_user_id<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        let auth = self.find();
        Box::pin(async move { Ok(auth) })
    }

    fn find_by_login<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        let auth = self.find();
        Box::pin(async move { Ok(auth) })
    }

    fn find_for_password_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        let auth = self.find().filter(|auth| auth.is_email_verified);
        Box::pin(async move { Ok(auth) })
    }

    fn update<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        let mut state = self.state.lock().unwrap();
        if let Some(value) = changes.password_hash {
            state.password_hash = value;
        }
        let auth = state.clone();
        Box::pin(async move { Ok(auth) })
    }

    fn set_email_otp<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: SetEmailOtpArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn record_email_otp_failure<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, i32> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn clear_email_otp<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn mark_email_verified<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn delete<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, ()> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }
}

struct FakeResets {
    state: Mutex<Option<PasswordReset>>,
    base_auths: Arc<FakeBaseAuth>,
}

impl PasswordResetRepository for FakeResets {
    fn upsert<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        input: ResetCreateArgs,
    ) -> RepositoryFuture<'a, PasswordReset> {
        let now = Utc::now();
        let reset = PasswordReset {
            id: 1,
            user_id: input.user_id,
            otp_hash: input.otp_hash,
            session_id: input.session_id,
            expires_at: input.expires_at,
            sent_at: input.sent_at,
            attempts: 0,
            verified_at: None,
            created_at: now,
            updated_at: None,
        };
        *self.state.lock().unwrap() = Some(reset.clone());
        Box::pin(async move { Ok(reset) })
    }

    fn find_by_session<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, Option<PasswordReset>> {
        let reset = self
            .state
            .lock()
            .unwrap()
            .clone()
            .filter(|reset| reset.session_id == session_id);
        Box::pin(async move { Ok(reset) })
    }

    fn find_by_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Option<PasswordReset>> {
        let reset = self.state.lock().unwrap().clone();
        Box::pin(async move { Ok(reset) })
    }

    fn record_failure<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, i32> {
        let mut state = self.state.lock().unwrap();
        if let Some(reset) = state.as_mut() {
            reset.attempts += 1;
        }
        let attempts = state.as_ref().map(|reset| reset.attempts).unwrap_or(0);
        Box::pin(async move { Ok(attempts) })
    }

    fn mark_verified<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        expires_at: DateTime<Utc>,
        verified_at: DateTime<Utc>,
    ) -> RepositoryFuture<'a, PasswordReset> {
        let mut state = self.state.lock().unwrap();
        let reset = state.as_mut().expect("reset exists");
        reset.expires_at = expires_at;
        reset.verified_at = Some(verified_at);
        let reset = reset.clone();
        Box::pin(async move { Ok(reset) })
    }

    fn delete_by_session<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: &'a str,
    ) -> RepositoryFuture<'a, ()> {
        *self.state.lock().unwrap() = None;
        Box::pin(async { Ok(()) })
    }

    fn delete_by_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, ()> {
        *self.state.lock().unwrap() = None;
        Box::pin(async { Ok(()) })
    }

    fn complete<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        password_hash: &'a str,
        _: &'a str,
    ) -> RepositoryFuture<'a, ()> {
        self.base_auths.state.lock().unwrap().password_hash = password_hash.to_owned();
        *self.state.lock().unwrap() = None;
        Box::pin(async { Ok(()) })
    }
}

#[derive(Default)]
struct FakeCache {
    state: Mutex<Option<PasswordResetState>>,
}

impl PasswordResetCache for FakeCache {
    fn get<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a str,
    ) -> CacheFuture<'a, Option<PasswordResetState>> {
        let state = self.state.lock().unwrap().clone();
        Box::pin(async move { state })
    }

    fn set<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a str,
        state: &'a PasswordResetState,
    ) -> CacheFuture<'a, ()> {
        *self.state.lock().unwrap() = Some(state.clone());
        Box::pin(async {})
    }

    fn remove<'a>(&'a self, _: &'a AppContext, _: &'a str) -> CacheFuture<'a, ()> {
        *self.state.lock().unwrap() = None;
        Box::pin(async {})
    }
}

#[derive(Default)]
struct FakeMailer {
    fail: bool,
    last_code: Mutex<Option<String>>,
}

impl PasswordResetMailer for FakeMailer {
    fn is_configured(&self) -> bool {
        true
    }

    fn send_code<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a str,
        code: &'a str,
        _: Duration,
    ) -> PasswordResetMessagingFuture<'a, ()> {
        if self.fail {
            return Box::pin(async { Err(PasswordResetError::DeliveryFailed) });
        }
        *self.last_code.lock().unwrap() = Some(code.to_owned());
        Box::pin(async { Ok(()) })
    }
}

struct FakePassword;

impl Password for FakePassword {
    fn hash(&self, password: &str) -> Result<String, PasswordError> {
        Ok(format!("hash:{password}"))
    }

    fn compare(&self, _: &str, _: &str) -> Result<(), PasswordError> {
        Ok(())
    }
}

struct AllowValidator;

impl AuthValidator for AllowValidator {
    fn username(&self, _: &AppContext, _: &str) -> Result<(), ValidatorError> {
        Ok(())
    }

    fn password(&self, _: &AppContext, _: &str) -> Result<(), ValidatorError> {
        Ok(())
    }
}

impl EmailVerificationValidator for AllowValidator {
    fn otp(&self, _: &AppContext, _: &str) -> Result<(), ValidatorError> {
        Ok(())
    }
}

fn logger() -> Arc<dyn Logger> {
    Arc::new(WriterLogger::new(
        std::io::sink(),
        Format::Json,
        Level::None,
    ))
}

fn context() -> AppContext {
    AppContext {
        actor: Some("open".into()),
        claims: Some(AccessClaims {
            user_id: 7,
            name: "Ada".into(),
            role_id: 3,
            role_name: "User".into(),
            role: "user".into(),
        }),
        ..AppContext::default()
    }
}

fn build(
    fail_delivery: bool,
) -> (
    Arc<FakeBaseAuth>,
    Arc<FakeResets>,
    Arc<FakeMailer>,
    PasswordResetManagement,
) {
    let base_auths = Arc::new(FakeBaseAuth::new());
    let resets = Arc::new(FakeResets {
        state: Mutex::new(None),
        base_auths: Arc::clone(&base_auths),
    });
    let mailer = Arc::new(FakeMailer {
        fail: fail_delivery,
        last_code: Mutex::new(None),
    });
    let management = PasswordResetManagement::new(
        Arc::clone(&base_auths) as Arc<dyn BaseAuthRepository>,
        Arc::clone(&resets) as Arc<dyn PasswordResetRepository>,
        Arc::new(FakeCache::default()),
        Arc::clone(&mailer) as Arc<dyn PasswordResetMailer>,
        Arc::new(HmacSha256Otp::new("test-secret")),
        Arc::new(FakePassword),
        Arc::new(AllowValidator),
        Arc::new(AllowValidator),
        logger(),
        Duration::from_secs(600),
        Duration::from_secs(30),
    );

    (base_auths, resets, mailer, management)
}

#[tokio::test]
async fn a_request_sends_a_code_and_returns_server_clocks() {
    let (_, resets, mailer, management) = build(false);

    let challenge = management
        .request_reset(
            &context(),
            RequestPasswordReset {
                identifier: "ada@example.test".into(),
            },
        )
        .await
        .unwrap();

    assert_eq!(challenge.email_hint, "a***@example.test");
    assert_eq!(challenge.expires_in_seconds, 600);
    assert_eq!(challenge.resend_after_seconds, 30);
    assert!(mailer.last_code.lock().unwrap().is_some());
    assert_eq!(
        resets.state.lock().unwrap().as_ref().unwrap().session_id,
        challenge.session_id
    );
}

#[tokio::test]
async fn an_unverified_email_is_unavailable() {
    let (base_auths, _, _, management) = build(false);
    base_auths.state.lock().unwrap().is_email_verified = false;

    let result = management
        .request_reset(
            &context(),
            RequestPasswordReset {
                identifier: "ada@example.test".into(),
            },
        )
        .await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::PasswordReset(
            PasswordResetError::Unavailable
        ))
    ));
}

#[tokio::test]
async fn resending_inside_the_window_is_refused() {
    let (_, _, _, management) = build(false);
    let challenge = management
        .request_reset(
            &context(),
            RequestPasswordReset {
                identifier: "ada".into(),
            },
        )
        .await
        .unwrap();

    let result = management
        .resend_reset(
            &context(),
            ResendPasswordReset {
                session_id: challenge.session_id,
            },
        )
        .await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::PasswordReset(
            PasswordResetError::ResendTooSoon { .. }
        ))
    ));
}

#[tokio::test]
async fn verifying_then_completing_changes_the_password() {
    let (base_auths, _, mailer, management) = build(false);
    let context = context();
    let challenge = management
        .request_reset(
            &context,
            RequestPasswordReset {
                identifier: "ada".into(),
            },
        )
        .await
        .unwrap();
    let code = mailer.last_code.lock().unwrap().clone().unwrap();

    management
        .verify_reset(
            &context,
            VerifyPasswordReset {
                session_id: challenge.session_id.clone(),
                otp: code,
            },
        )
        .await
        .unwrap();

    management
        .complete_reset(
            &context,
            CompletePasswordReset {
                session_id: challenge.session_id,
                new_password: "NewPassword1!".into(),
            },
        )
        .await
        .unwrap();

    assert_eq!(base_auths.snapshot().password_hash, "hash:NewPassword1!");
}

#[tokio::test]
async fn completing_before_verifying_is_refused() {
    let (_, _, _, management) = build(false);
    let context = context();
    let challenge = management
        .request_reset(
            &context,
            RequestPasswordReset {
                identifier: "ada".into(),
            },
        )
        .await
        .unwrap();

    let result = management
        .complete_reset(
            &context,
            CompletePasswordReset {
                session_id: challenge.session_id,
                new_password: "NewPassword1!".into(),
            },
        )
        .await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::PasswordReset(
            PasswordResetError::NotVerified
        ))
    ));
}

#[tokio::test]
async fn delivery_failure_discards_the_reset() {
    let (_, resets, _, management) = build(true);

    let result = management
        .request_reset(
            &context(),
            RequestPasswordReset {
                identifier: "ada".into(),
            },
        )
        .await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::PasswordReset(
            PasswordResetError::DeliveryFailed
        ))
    ));
    assert!(resets.state.lock().unwrap().is_none());
}
