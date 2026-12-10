use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use chrono::{Duration as ChronoDuration, Utc};
use pas_hq_app::{
    application::profile::EmailVerificationManagement,
    domain::{
        contracts::{
            caching::{CacheFuture, EmailVerificationCache, EmailVerificationState},
            messaging::{EmailVerificationMailer, MessagingFuture},
            repository::{
                RepositoryFuture,
                base_auth::{BaseAuthRepository, CreateArgs, SetEmailOtpArgs, UpdateArgs},
            },
            utility::{DbExecutor, Logger, Otp},
            validator::EmailVerificationValidator,
        },
        models::{
            AccessClaims, AppContext, EmailVerificationError, RepositoryError, ValidatorError,
            entity::BaseAuth,
            logger::{Format, Level},
        },
        usecases::profile::email_verify::{ManageEmailVerification, VerifyEmail},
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
                password_hash: "hash".into(),
                email: Some("ada@example.test".into()),
                phone: None,
                is_email_verified: false,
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

    fn set_expired_challenge(&self, hashed_code: String, session_id: String) {
        let mut state = self.state.lock().unwrap();
        state.email_otp_hash = Some(hashed_code);
        state.email_otp_session_id = Some(session_id);
        state.email_otp_expires_at = Some(Utc::now() - ChronoDuration::seconds(1));
        state.email_otp_sent_at = Some(Utc::now() - ChronoDuration::minutes(1));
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
        let auth = self.snapshot();
        Box::pin(async move { Ok(Some(auth)) })
    }

    fn find_by_user_id<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        let auth = self.snapshot();
        Box::pin(async move { Ok(Some(auth)) })
    }

    fn find_by_login<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async { Ok(None) })
    }

    fn find_for_password_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async { Ok(None) })
    }

    fn update<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        let mut state = self.state.lock().unwrap();
        if let Some(value) = changes.email {
            state.email = Some(value);
        }
        if changes.clear_email {
            state.email = None;
        }
        if let Some(value) = changes.is_email_verified {
            state.is_email_verified = value;
        }
        let auth = state.clone();
        Box::pin(async move { Ok(auth) })
    }

    fn set_email_otp<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        input: SetEmailOtpArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        let mut state = self.state.lock().unwrap();
        state.email_otp_hash = Some(input.hashed_code);
        state.email_otp_session_id = Some(input.session_id);
        state.email_otp_expires_at = Some(input.expires_at);
        state.email_otp_sent_at = Some(input.sent_at);
        state.email_otp_attempts = 0;
        let auth = state.clone();
        Box::pin(async move { Ok(auth) })
    }

    fn record_email_otp_failure<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, i32> {
        let mut state = self.state.lock().unwrap();
        state.email_otp_attempts += 1;
        let attempts = state.email_otp_attempts;
        Box::pin(async move { Ok(attempts) })
    }

    fn clear_email_otp<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        let mut state = self.state.lock().unwrap();
        state.email_otp_hash = None;
        state.email_otp_session_id = None;
        state.email_otp_expires_at = None;
        state.email_otp_sent_at = None;
        state.email_otp_attempts = 0;
        let auth = state.clone();
        Box::pin(async move { Ok(auth) })
    }

    fn mark_email_verified<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        let mut state = self.state.lock().unwrap();
        state.is_email_verified = true;
        state.email_otp_hash = None;
        state.email_otp_session_id = None;
        state.email_otp_expires_at = None;
        state.email_otp_sent_at = None;
        state.email_otp_attempts = 0;
        let auth = state.clone();
        Box::pin(async move { Ok(auth) })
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

#[derive(Default)]
struct FakeCache {
    state: Mutex<Option<EmailVerificationState>>,
}

impl EmailVerificationCache for FakeCache {
    fn get<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> CacheFuture<'a, Option<EmailVerificationState>> {
        let state = self.state.lock().unwrap().clone();
        Box::pin(async move { state })
    }

    fn set<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        state: &'a EmailVerificationState,
    ) -> CacheFuture<'a, ()> {
        *self.state.lock().unwrap() = Some(state.clone());
        Box::pin(async {})
    }

    fn remove<'a>(&'a self, _: &'a AppContext, _: i64) -> CacheFuture<'a, ()> {
        *self.state.lock().unwrap() = None;
        Box::pin(async {})
    }
}

#[derive(Default)]
struct FakeMailer {
    fail: bool,
    last_code: Mutex<Option<String>>,
}

impl EmailVerificationMailer for FakeMailer {
    fn is_configured(&self) -> bool {
        true
    }

    fn send_code<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a str,
        code: &'a str,
        _: Duration,
    ) -> MessagingFuture<'a, ()> {
        if self.fail {
            return Box::pin(async { Err(EmailVerificationError::DeliveryFailed) });
        }
        *self.last_code.lock().unwrap() = Some(code.to_owned());
        Box::pin(async { Ok(()) })
    }
}

struct AllowValidator;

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
        actor: Some("Ada".into()),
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
    Arc<FakeMailer>,
    Arc<FakeCache>,
    EmailVerificationManagement,
) {
    let base_auths = Arc::new(FakeBaseAuth::new());
    let mailer = Arc::new(FakeMailer {
        fail: fail_delivery,
        last_code: Mutex::new(None),
    });
    let cache = Arc::new(FakeCache::default());
    let management = EmailVerificationManagement::new(
        Arc::clone(&base_auths) as Arc<dyn BaseAuthRepository>,
        Arc::clone(&mailer) as Arc<dyn EmailVerificationMailer>,
        Arc::new(HmacSha256Otp::new("test-secret")),
        Arc::clone(&cache) as Arc<dyn EmailVerificationCache>,
        Arc::new(AllowValidator),
        logger(),
        Duration::from_secs(300),
        Duration::from_secs(20),
    );

    (base_auths, mailer, cache, management)
}

#[tokio::test]
async fn sending_stores_a_challenge_and_returns_the_server_clocks() {
    let (base_auths, mailer, cache, management) = build(false);

    let challenge = management
        .send_email_verification(&context())
        .await
        .unwrap();

    assert_eq!(challenge.email, "ada@example.test");
    assert_eq!(challenge.expires_in_seconds, 300);
    assert_eq!(challenge.resend_after_seconds, 20);
    assert_eq!(
        challenge.session_id,
        base_auths.snapshot().email_otp_session_id.unwrap()
    );
    assert!(mailer.last_code.lock().unwrap().is_some());
    assert!(cache.state.lock().unwrap().is_some());
}

#[tokio::test]
async fn resending_inside_the_window_is_refused() {
    let (_, _, _, management) = build(false);
    let context = context();

    management.send_email_verification(&context).await.unwrap();
    let error = management
        .send_email_verification(&context)
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::ResendTooSoon { .. }
        )
    ));
}

#[tokio::test]
async fn delivery_failure_discards_the_challenge() {
    let (base_auths, _, cache, management) = build(true);

    let result = management.send_email_verification(&context()).await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::DeliveryFailed
        ))
    ));
    assert!(base_auths.snapshot().email_otp_hash.is_none());
    assert!(cache.state.lock().unwrap().is_none());
}

#[tokio::test]
async fn a_correct_code_marks_the_email_verified() {
    let (base_auths, mailer, cache, management) = build(false);
    let context = context();

    let challenge = management.send_email_verification(&context).await.unwrap();
    let code = mailer.last_code.lock().unwrap().clone().unwrap();

    management
        .verify_email(
            &context,
            VerifyEmail {
                session_id: challenge.session_id,
                otp: code,
            },
        )
        .await
        .unwrap();

    let auth = base_auths.snapshot();
    assert!(auth.is_email_verified);
    assert!(auth.email_otp_hash.is_none());
    assert!(cache.state.lock().unwrap().is_none());
}

#[tokio::test]
async fn repeated_wrong_codes_discard_the_challenge() {
    let (base_auths, _, _, management) = build(false);
    let context = context();
    let challenge = management.send_email_verification(&context).await.unwrap();

    for _ in 0..4 {
        let error = management
            .verify_email(
                &context,
                VerifyEmail {
                    session_id: challenge.session_id.clone(),
                    otp: "000000".into(),
                },
            )
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            pas_hq_app::domain::models::UsecaseError::EmailVerification(
                EmailVerificationError::InvalidCode
            )
        ));
    }

    let final_error = management
        .verify_email(
            &context,
            VerifyEmail {
                session_id: challenge.session_id,
                otp: "000000".into(),
            },
        )
        .await
        .unwrap_err();

    assert!(matches!(
        final_error,
        pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::AttemptsExceeded
        )
    ));
    assert!(base_auths.snapshot().email_otp_hash.is_none());
}

#[tokio::test]
async fn an_expired_challenge_is_refused() {
    let (base_auths, _, _, management) = build(false);
    let otp = HmacSha256Otp::new("test-secret");
    let hashed = otp.hash("123456").unwrap();
    base_auths.set_expired_challenge(hashed, "expired-session".into());

    let result = management
        .verify_email(
            &context(),
            VerifyEmail {
                session_id: "expired-session".into(),
                otp: "123456".into(),
            },
        )
        .await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::Expired
        ))
    ));
}

#[tokio::test]
async fn an_account_without_an_email_is_refused() {
    let (base_auths, _, _, management) = build(false);
    base_auths.state.lock().unwrap().email = None;

    let result = management.send_email_verification(&context()).await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::EmailMissing
        ))
    ));
}

#[tokio::test]
async fn an_already_verified_account_is_refused() {
    let (base_auths, _, _, management) = build(false);
    base_auths.state.lock().unwrap().is_email_verified = true;

    let result = management.send_email_verification(&context()).await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::AlreadyVerified
        ))
    ));
}
