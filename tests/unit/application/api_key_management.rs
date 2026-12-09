use std::sync::{Arc, Mutex};

use pas_hq_app::{
    application::access::ApiKeyManagement,
    domain::{
        contracts::{
            caching::{ApiKeyClaimsCache, CacheFuture},
            repository::{
                Pagination, RepositoryFuture,
                api_key::{ApiKeyRepository, CreateArgs, ListArgs, RotateArgs},
            },
            utility::{ApiKey as ApiKeyGenerator, DbExecutor, Logger},
            validator::ApiKeyValidator,
        },
        models::{
            AccessClaims, AppContext, RepositoryError, ValidatorError,
            entity::ApiKey as ApiKeyEntity,
            logger::{Format, Level},
        },
        usecases::{
            PageSlice,
            access::api_key::{ManageApiKey, SetApiKeyActive},
            shared::PermissionGuard,
        },
    },
    infrastructure::utility::{api_key::Sha256ApiKey, logger::WriterLogger},
};

struct FakeKeys {
    key: ApiKeyEntity,
}

impl FakeKeys {
    fn new() -> Self {
        Self {
            key: ApiKeyEntity {
                id: 1,
                user_id: 7,
                user_name: "Ada".into(),
                name: "Deploy".into(),
                description: String::new(),
                redacted: "pas-abcd…wxyz".into(),
                hashed_key: "digest".into(),
                is_active: true,
                created_at: chrono::Utc::now(),
                updated_at: None,
                created_by: Some(7),
                updated_by: None,
            },
        }
    }
}

impl ApiKeyRepository for FakeKeys {
    fn create<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: CreateArgs,
    ) -> RepositoryFuture<'a, ApiKeyEntity> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn find_by_id<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Option<ApiKeyEntity>> {
        let key = self.key.clone();
        Box::pin(async move { Ok(Some(key)) })
    }

    fn list_by_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: Pagination,
    ) -> RepositoryFuture<'a, PageSlice<ApiKeyEntity>> {
        Box::pin(async { Ok(PageSlice::of(Vec::new())) })
    }

    fn list_all<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: ListArgs,
    ) -> RepositoryFuture<'a, PageSlice<ApiKeyEntity>> {
        Box::pin(async { Ok(PageSlice::of(Vec::new())) })
    }

    fn hashes_by_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        Box::pin(async { Ok(vec!["digest".into()]) })
    }

    fn rotate<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        _: RotateArgs,
    ) -> RepositoryFuture<'a, ApiKeyEntity> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn set_active<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
        is_active: bool,
        _: Option<i64>,
    ) -> RepositoryFuture<'a, ApiKeyEntity> {
        let mut key = self.key.clone();
        key.is_active = is_active;
        Box::pin(async move { Ok(key) })
    }

    fn delete<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, ApiKeyEntity> {
        Box::pin(async { Err(RepositoryError::Unimplemented) })
    }

    fn delete_by_user_id<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn find_auth_by_hash<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn DbExecutor>,
        _: &'a str,
    ) -> RepositoryFuture<'a, Option<pas_hq_app::domain::contracts::repository::api_key::ApiKeyAuth>>
    {
        Box::pin(async { Ok(None) })
    }
}

#[derive(Default)]
struct RecordingCache {
    removed: Mutex<Vec<String>>,
}

impl ApiKeyClaimsCache for RecordingCache {
    fn get<'a>(&'a self, _: &'a AppContext, _: &'a str) -> CacheFuture<'a, Option<AccessClaims>> {
        Box::pin(async { None })
    }

    fn set<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a str,
        _: &'a AccessClaims,
    ) -> CacheFuture<'a, ()> {
        Box::pin(async {})
    }

    fn remove<'a>(&'a self, _: &'a AppContext, key_hash: &'a str) -> CacheFuture<'a, ()> {
        self.removed.lock().unwrap().push(key_hash.to_owned());
        Box::pin(async {})
    }
}

struct AllowGuard;

impl PermissionGuard for AllowGuard {
    fn require<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a [&'a str],
    ) -> pas_hq_app::domain::usecases::UsecaseFuture<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}

struct AllowValidator;

impl ApiKeyValidator for AllowValidator {
    fn name(&self, _: &AppContext, _: &str) -> Result<(), ValidatorError> {
        Ok(())
    }

    fn description(&self, _: &AppContext, _: &str) -> Result<(), ValidatorError> {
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

fn build() -> (Arc<RecordingCache>, ApiKeyManagement) {
    let cache = Arc::new(RecordingCache::default());
    let generator: Arc<dyn ApiKeyGenerator> = Arc::new(Sha256ApiKey);
    let management = ApiKeyManagement::new(
        Arc::new(FakeKeys::new()) as Arc<dyn ApiKeyRepository>,
        Arc::clone(&cache) as Arc<dyn ApiKeyClaimsCache>,
        generator,
        Arc::new(AllowValidator),
        Arc::new(AllowGuard),
        logger(),
    );

    (cache, management)
}

fn context() -> AppContext {
    AppContext {
        actor: Some("Ada".into()),
        claims: Some(AccessClaims {
            user_id: 1,
            name: "Ada".into(),
            role_id: 2,
            role_name: "Administrator".into(),
            role: "admin".into(),
        }),
        ..AppContext::default()
    }
}

#[tokio::test]
async fn deactivating_a_key_drops_its_cached_claims() {
    let (cache, management) = build();

    management
        .set_api_key_active(
            &context(),
            SetApiKeyActive {
                id: 1,
                is_active: false,
            },
        )
        .await
        .unwrap();

    assert_eq!(cache.removed.lock().unwrap().as_slice(), ["digest"]);
}

#[tokio::test]
async fn reactivating_a_key_also_drops_any_cached_claims() {
    let (cache, management) = build();

    management
        .set_api_key_active(
            &context(),
            SetApiKeyActive {
                id: 1,
                is_active: true,
            },
        )
        .await
        .unwrap();

    assert_eq!(cache.removed.lock().unwrap().as_slice(), ["digest"]);
}
