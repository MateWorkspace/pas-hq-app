use std::{error::Error, fmt, io, str::FromStr, sync::Arc};

use aws_credential_types::Credentials;
use aws_sdk_s3::{
    Client as S3Client,
    config::Region,
    error::SdkError,
    operation::{create_bucket::CreateBucketError, head_bucket::HeadBucketError},
    types::{BucketLocationConstraint, CreateBucketConfiguration},
};
use sqlx::{
    ConnectOptions, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};

use crate::{
    domain::{
        contracts::caching::Cache,
        contracts::utility::Logger,
        models::{AppContext, AppEnv, CacheBackend, logger::Meta},
    },
    infrastructure::{
        caching::{MokaCache, RedisCache},
        utility::logger::WriterLogger,
    },
};

/// Every connection to the outside world, built once at startup.
pub struct Drivers {
    pub logger: Arc<dyn Logger>,
    pub pool: PgPool,
    pub cache: Arc<dyn Cache>,
    pub object_storage: Option<ObjectStorageClient>,
}

/// The two endpoints object storage needs, resolved by the driver.
#[derive(Clone)]
pub struct ObjectStorageClient {
    pub client: S3Client,
    pub signer: S3Client,
}

/// Structured stdout logger driven by the configured format and level.
pub fn logger(env: &AppEnv) -> Arc<dyn Logger> {
    Arc::new(WriterLogger::new(
        io::stdout(),
        env.logger_format,
        env.logger_level,
    ))
}

pub async fn build(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Drivers, DriverError> {
    let pool = connect(env).await?;
    let cache = cache(env, logger.clone()).await?;
    let object_storage = object_storage(env, logger.clone()).await?;

    Ok(Drivers {
        logger,
        pool,
        cache,
        object_storage,
    })
}

async fn connect(env: &AppEnv) -> Result<PgPool, DriverError> {
    let postgres_ssl_mode =
        PgSslMode::from_str(&env.postgres_ssl_mode).map_err(|_| DriverError::InvalidSslMode)?;

    let options = PgConnectOptions::new_without_pgpass()
        .host(&env.postgres_host)
        .port(env.postgres_port)
        .username(&env.postgres_username)
        .password(&env.postgres_password)
        .database(&env.postgres_database)
        .ssl_mode(postgres_ssl_mode)
        .application_name(env!("CARGO_PKG_NAME"))
        .disable_statement_logging();

    PgPoolOptions::new()
        .max_connections(env.postgres_max_connections)
        .acquire_timeout(env.postgres_connect_timeout)
        .connect_with(options)
        .await
        .map_err(DriverError::Database)
}

/// Select and open the configured cache backend.
async fn cache(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Arc<dyn Cache>, DriverError> {
    match env.cache_backend {
        CacheBackend::Moka => Ok(Arc::new(MokaCache::new(
            env.cache_max_capacity,
            env.cache_individual_ttl,
            env.cache_list_ttl,
        ))),
        CacheBackend::Redis => Ok(Arc::new(
            RedisCache::new(
                &env.redis_url,
                env.cache_individual_ttl,
                env.cache_list_ttl,
                logger,
            )
            .await
            .map_err(DriverError::Cache)?,
        )),
    }
}

/// Build the object-storage clients, or `None` when no endpoint is configured.
///
/// The bucket is confirmed (and created if absent) before the adapter is built, so a
/// misconfigured or unreachable store stops startup instead of failing the first
/// upload.
async fn object_storage(
    env: &AppEnv,
    logger: Arc<dyn Logger>,
) -> Result<Option<ObjectStorageClient>, DriverError> {
    if !env.s3_enabled() {
        return Ok(None);
    }

    let credentials = Credentials::new(
        env.s3_access_key.clone(),
        env.s3_secret_key.clone(),
        None,
        None,
        "pas-hq-app",
    );

    let client = s3_client(&env.s3_uri, &env.s3_region, &credentials);
    let created = ensure_bucket(&client, env).await?;

    logger.info(
        &AppContext::default(),
        "composition/storage",
        if created {
            "object-storage bucket created"
        } else {
            "object-storage bucket confirmed"
        },
        Some(&Meta::from([(
            "bucket".into(),
            env.s3_bucket.clone().into(),
        )])),
    );

    Ok(Some(ObjectStorageClient {
        client,
        signer: s3_client(&env.s3_base_url_replace, &env.s3_region, &credentials),
    }))
}

/// Confirm the configured bucket exists, creating it when it does not.
///
/// `HeadBucket` is the only portable existence check: a missing bucket surfaces as
/// a `NotFound` service error. Anything else — a bad credential, a wrong endpoint,
/// a network fault — is a startup failure, because guessing past it would hide a
/// misconfiguration until the first upload. Returns `true` when the bucket was
/// created by this call.
async fn ensure_bucket(client: &S3Client, env: &AppEnv) -> Result<bool, DriverError> {
    match client.head_bucket().bucket(&env.s3_bucket).send().await {
        Ok(_) => Ok(false),
        Err(error) if missing_bucket(&error) => {
            create_bucket(client, env).await?;
            Ok(true)
        }
        Err(error) => Err(DriverError::ObjectStorage(Box::new(error))),
    }
}

/// True when the `HeadBucket` failure means the bucket is absent, not unreachable.
fn missing_bucket(error: &SdkError<HeadBucketError>) -> bool {
    match error.as_service_error() {
        Some(service) => service.is_not_found(),
        // Some S3-compatible servers answer `HEAD` with a bare 404 and no body, which
        // the SDK cannot turn into a typed `NotFound`; the status is the only signal.
        None => error
            .raw_response()
            .is_some_and(|response| response.status().as_u16() == 404),
    }
}

/// Create the bucket the deployment asked for, tolerating a concurrent creator.
///
/// `us-east-1` must omit the location configuration: AWS rejects an explicit
/// constraint for that region, while every other region requires one.
async fn create_bucket(client: &S3Client, env: &AppEnv) -> Result<(), DriverError> {
    let mut request = client.create_bucket().bucket(&env.s3_bucket);

    if env.s3_region != "us-east-1" {
        request = request.create_bucket_configuration(
            CreateBucketConfiguration::builder()
                .location_constraint(BucketLocationConstraint::from(env.s3_region.as_str()))
                .build(),
        );
    }

    match request.send().await {
        Ok(_) => Ok(()),
        // A parallel replica may have created the same bucket between the check and
        // this call; that is the outcome we wanted, not a failure.
        Err(error) if already_owned(&error) => Ok(()),
        Err(error) => Err(DriverError::ObjectStorage(Box::new(error))),
    }
}

/// True when `CreateBucket` failed only because the caller already owns the bucket.
fn already_owned(error: &SdkError<CreateBucketError>) -> bool {
    error.as_service_error().is_some_and(|service| {
        service.is_bucket_already_owned_by_you() || service.is_bucket_already_exists()
    })
}

/// One SDK client pointed at `endpoint`, with path-style addressing.
fn s3_client(endpoint: &str, region: &str, credentials: &Credentials) -> S3Client {
    let config = aws_sdk_s3::Config::builder()
        .behavior_version_latest()
        .region(Region::new(region.to_owned()))
        .credentials_provider(credentials.clone())
        .endpoint_url(endpoint)
        .force_path_style(true)
        .build();

    S3Client::from_conf(config)
}

#[derive(Debug)]
pub enum DriverError {
    InvalidSslMode,
    Database(sqlx::Error),
    Cache(redis::RedisError),
    ObjectStorage(Box<dyn Error + Send + Sync>),
}

impl fmt::Display for DriverError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSslMode => formatter.write_str("PostgreSQL SSL mode is invalid"),
            Self::Database(_) => formatter.write_str("could not initialize the PostgreSQL pool"),
            Self::Cache(_) => formatter.write_str("could not initialize the Redis cache"),
            Self::ObjectStorage(_) => {
                formatter.write_str("could not confirm the object-storage bucket")
            }
        }
    }
}

impl Error for DriverError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidSslMode => None,
            Self::Database(source) => Some(source),
            Self::Cache(source) => Some(source),
            Self::ObjectStorage(source) => Some(source.as_ref()),
        }
    }
}

#[cfg(test)]
mod tests {
    use aws_sdk_s3::{
        config::http::HttpResponse,
        error::{ErrorMetadata, SdkError},
        operation::{create_bucket::CreateBucketError, head_bucket::HeadBucketError},
        primitives::SdkBody,
        types::error::{BucketAlreadyExists, BucketAlreadyOwnedByYou, NotFound},
    };

    use super::{already_owned, missing_bucket};

    /// A raw response with `status` and no body, which is what a bare `HEAD` answer
    /// looks like before the SDK tries to parse it.
    fn response(status: u16) -> HttpResponse {
        HttpResponse::new(status.try_into().expect("valid status"), SdkBody::empty())
    }

    fn head_service_error(error: HeadBucketError) -> SdkError<HeadBucketError> {
        SdkError::service_error(error, response(404))
    }

    fn create_service_error(error: CreateBucketError) -> SdkError<CreateBucketError> {
        SdkError::service_error(error, response(409))
    }

    #[test]
    fn a_typed_not_found_means_the_bucket_is_missing() {
        assert!(missing_bucket(&head_service_error(
            HeadBucketError::NotFound(NotFound::builder().build())
        )));
    }

    /// A server that answers `HEAD` with a bare 404 and no parseable body cannot be
    /// turned into a typed error, so the status code is the only signal.
    #[test]
    fn a_bare_404_is_read_as_a_missing_bucket() {
        let error: SdkError<HeadBucketError> =
            SdkError::response_error(std::io::Error::other("404 with no body"), response(404));

        assert!(missing_bucket(&error));
    }

    /// A wrong credential or a transient outage also fails `HeadBucket`, and must
    /// stop startup rather than being mistaken for an absent bucket.
    #[test]
    fn a_server_error_is_not_a_missing_bucket() {
        let error: SdkError<HeadBucketError> =
            SdkError::response_error(std::io::Error::other("upstream failed"), response(500));

        assert!(!missing_bucket(&error));
    }

    #[test]
    fn an_already_owned_bucket_is_success() {
        assert!(already_owned(&create_service_error(
            CreateBucketError::BucketAlreadyOwnedByYou(BucketAlreadyOwnedByYou::builder().build())
        )));
        assert!(already_owned(&create_service_error(
            CreateBucketError::BucketAlreadyExists(BucketAlreadyExists::builder().build())
        )));
    }

    #[test]
    fn a_denied_create_is_a_failure() {
        let denied =
            CreateBucketError::generic(ErrorMetadata::builder().code("AccessDenied").build());

        assert!(!already_owned(&create_service_error(denied)));
    }
}
