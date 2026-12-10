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
                base_auth::{BaseAuthRepository, CreateArgs, UpdateArgs},
                email_verification::{
                    CreateArgs as VerificationCreateArgs, EmailVerificationRepository,
                },
            },
            utility::{DbExecutor, Logger, Otp},
            validator::EmailVerificationValidator,
        },
        models::{
            AccessClaims, AppContext, EmailVerificationError, RepositoryError, ValidatorError,
            entity::{BaseAuth, EmailVerification},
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

    fn mark_email_verified<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        let mut state = self.state.lock().unwrap();
        state.is_email_verified = true;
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

struct FakeVerifications {
    state: Mutex<Option<EmailVerification>>,
}

impl FakeVerifications {
    fn new() -> Self {
        Self {
            state: Mutex::new(None),
        }
    }

    fn snapshot(&self) -> Option<EmailVerification> {
        self.state.lock().unwrap().clone()
    }

    fn set_expired(&self, hashed_code: String, session_id: String) {
        *self.state.lock().unwrap() = Some(EmailVerification {
            id: 1,
            user_id: 7,
            otp_hash: hashed_code,
            session_id,
            expires_at: Utc::now() - ChronoDuration::seconds(1),
            sent_at: Utc::now() - ChronoDuration::minutes(1),
            attempts: 0,
            created_at: Utc::now(),
            updated_at: None,
        });
    }
}

impl EmailVerificationRepository for FakeVerifications {
    fn upsert<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        input: VerificationCreateArgs,
    ) -> RepositoryFuture<'a, EmailVerification> {
        let now = Utc::now();
        let row = EmailVerification {
            id: 1,
            user_id: input.user_id,
            otp_hash: input.otp_hash,
            session_id: input.session_id,
            expires_at: input.expires_at,
            sent_at: input.sent_at,
            attempts: 0,
            created_at: now,
            updated_at: None,
        };
        *self.state.lock().unwrap() = Some(row.clone());
        Box::pin(async move { Ok(row) })
    }

    fn find_by_session<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, Option<EmailVerification>> {
        let row = self.snapshot().filter(|row| row.session_id == session_id);
        Box::pin(async move { Ok(row) })
    }

    fn find_by_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Option<EmailVerification>> {
        let row = self.snapshot();
        Box::pin(async move { Ok(row) })
    }

    fn record_failure<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, i32> {
        let mut state = self.state.lock().unwrap();
        if let Some(row) = state.as_mut() {
            row.attempts += 1;
        }
        let attempts = state.as_ref().map(|row| row.attempts).unwrap_or(0);
        Box::pin(async move { Ok(attempts) })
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
    Arc<FakeVerifications>,
    Arc<FakeMailer>,
    Arc<FakeCache>,
    EmailVerificationManagement,
) {
    let base_auths = Arc::new(FakeBaseAuth::new());
    let verifications = Arc::new(FakeVerifications::new());
    let mailer = Arc::new(FakeMailer {
        fail: fail_delivery,
        last_code: Mutex::new(None),
    });
    let cache = Arc::new(FakeCache::default());
    let management = EmailVerificationManagement::new(
        Arc::clone(&base_auths) as Arc<dyn BaseAuthRepository>,
        Arc::clone(&verifications) as Arc<dyn EmailVerificationRepository>,
        Arc::clone(&mailer) as Arc<dyn EmailVerificationMailer>,
        Arc::new(HmacSha256Otp::new("test-secret")),
        Arc::clone(&cache) as Arc<dyn EmailVerificationCache>,
        Arc::new(AllowValidator),
        logger(),
        Duration::from_secs(300),
        Duration::from_secs(20),
    );

    (base_auths, verifications, mailer, cache, management)
}

#[tokio::test]
async fn sending_stores_a_challenge_and_returns_the_server_clocks() {
    let (_, verifications, mailer, cache, management) = build(false);

    let challenge = management
        .send_email_verification(&context())
        .await
        .unwrap();

    assert_eq!(challenge.email, "ada@example.test");
    assert_eq!(challenge.expires_in_seconds, 300);
    assert_eq!(challenge.resend_after_seconds, 20);
    assert_eq!(
        challenge.session_id,
        verifications.snapshot().unwrap().session_id
    );
    assert!(mailer.last_code.lock().unwrap().is_some());
    assert!(cache.state.lock().unwrap().is_some());
}

#[tokio::test]
async fn resending_inside_the_window_is_refused() {
    let (_, _, _, _, management) = build(false);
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
    let (_, verifications, _, cache, management) = build(true);

    let result = management.send_email_verification(&context()).await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::DeliveryFailed
        ))
    ));
    assert!(verifications.snapshot().is_none());
    assert!(cache.state.lock().unwrap().is_none());
}

#[tokio::test]
async fn a_correct_code_marks_the_email_verified() {
    let (base_auths, verifications, mailer, cache, management) = build(false);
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

    assert!(base_auths.snapshot().is_email_verified);
    assert!(verifications.snapshot().is_none());
    assert!(cache.state.lock().unwrap().is_none());
}

#[tokio::test]
async fn repeated_wrong_codes_discard_the_challenge() {
    let (_, verifications, _, _, management) = build(false);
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
    assert!(verifications.snapshot().is_none());
}

#[tokio::test]
async fn an_expired_challenge_is_refused() {
    let (_, verifications, _, _, management) = build(false);
    let otp = HmacSha256Otp::new("test-secret");
    let hashed = otp.hash("123456").unwrap();
    verifications.set_expired(hashed, "expired-session".into());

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
    let (base_auths, _, _, _, management) = build(false);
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
    let (base_auths, _, _, _, management) = build(false);
    base_auths.state.lock().unwrap().is_email_verified = true;

    let result = management.send_email_verification(&context()).await;

    assert!(matches!(
        result,
        Err(pas_hq_app::domain::models::UsecaseError::EmailVerification(
            EmailVerificationError::AlreadyVerified
        ))
    ));
}
