use std::{error::Error, fmt, io, str::FromStr, sync::Arc};

use aws_credential_types::Credentials;
use aws_sdk_s3::Client as S3Client;
use sqlx::{
    ConnectOptions, PgPool,
    postgres::{PgConnectOptions, PgSslMode},
};

use crate::{
    domain::{
        contracts::{
            caching::Cache,
            messaging::{EmailVerificationMailer, PasswordResetMailer},
            utility::Logger,
        },
        models::{AppContext, AppEnv, CacheBackend, logger::Meta},
    },
    infrastructure::{
        caching::{MokaCache, RedisCache},
        messaging,
        utility::logger::WriterLogger,
    },
};

use super::{driver_bucket_utils, driver_database_utils};

/// Every connection to the outside world, built once at startup.
pub struct Drivers {
    pub logger: Arc<dyn Logger>,
    pub pool: PgPool,
    pub cache: Arc<dyn Cache>,
    pub object_storage: Option<ObjectStorageClient>,
    pub email_verification_mailer: Arc<dyn EmailVerificationMailer>,
    pub password_reset_mailer: Arc<dyn PasswordResetMailer>,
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
    let pool = connect(env, logger.clone()).await?;
    let cache = cache(env, logger.clone()).await?;
    let object_storage = object_storage(env, logger.clone()).await?;
    let mailers = messaging::build(env, logger.clone()).map_err(DriverError::Mailer)?;

    Ok(Drivers {
        logger,
        pool,
        cache,
        object_storage,
        email_verification_mailer: mailers.email_verification,
        password_reset_mailer: mailers.password_reset,
    })
}

/// Open the PostgreSQL pool, optionally creating the database when it is absent.
async fn connect(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<PgPool, DriverError> {
    let postgres_ssl_mode =
        PgSslMode::from_str(&env.postgres_ssl_mode).map_err(|_| DriverError::InvalidSslMode)?;

    let base = PgConnectOptions::new_without_pgpass()
        .host(&env.postgres_host)
        .port(env.postgres_port)
        .username(&env.postgres_username)
        .password(&env.postgres_password)
        .ssl_mode(postgres_ssl_mode)
        .application_name(env!("CARGO_PKG_NAME"))
        .disable_statement_logging();

    let (pool, created) = driver_database_utils::pool(
        &base,
        &env.postgres_database,
        env.postgres_create_database,
        env.postgres_max_connections,
        env.postgres_connect_timeout,
    )
    .await?;

    logger.info(
        &AppContext::default(),
        "composition/database",
        if created {
            "database created"
        } else {
            "database confirmed"
        },
        Some(&Meta::from([(
            "database".into(),
            env.postgres_database.clone().into(),
        )])),
    );

    Ok(pool)
}

/// Select and open the configured cache backend.
async fn cache(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Arc<dyn Cache>, DriverError> {
    match env.cache_backend {
        CacheBackend::Moka => Ok(Arc::new(MokaCache::new(
            env.cache_max_capacity,
            env.cache_individual_ttl,
            env.cache_list_ttl,
            env.auth_api_key_cache_ttl,
            env.email_verif_otp_expiry,
            env.password_reset_otp_expiry,
        ))),
        CacheBackend::Redis => Ok(Arc::new(
            RedisCache::new(
                &env.redis_url,
                env.cache_individual_ttl,
                env.cache_list_ttl,
                env.auth_api_key_cache_ttl,
                env.email_verif_otp_expiry,
                env.password_reset_otp_expiry,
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

    let client = driver_bucket_utils::client(&env.s3_uri, &env.s3_region, &credentials);
    let created = driver_bucket_utils::ensure(&client, &env.s3_bucket, &env.s3_region).await?;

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
        signer: driver_bucket_utils::client(&env.s3_base_url_replace, &env.s3_region, &credentials),
    }))
}

#[derive(Debug)]
pub enum DriverError {
    InvalidSslMode,
    Database(driver_database_utils::DatabaseError),
    Cache(redis::RedisError),
    ObjectStorage(driver_bucket_utils::BucketError),
    Mailer(messaging::MailerBuildError),
}

impl From<driver_database_utils::DatabaseError> for DriverError {
    fn from(error: driver_database_utils::DatabaseError) -> Self {
        Self::Database(error)
    }
}

impl From<driver_bucket_utils::BucketError> for DriverError {
    fn from(error: driver_bucket_utils::BucketError) -> Self {
        Self::ObjectStorage(error)
    }
}

impl fmt::Display for DriverError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSslMode => formatter.write_str("PostgreSQL SSL mode is invalid"),
            Self::Database(error) => error.fmt(formatter),
            Self::Cache(_) => formatter.write_str("could not initialize the Redis cache"),
            Self::ObjectStorage(error) => error.fmt(formatter),
            Self::Mailer(error) => error.fmt(formatter),
        }
    }
}

impl Error for DriverError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidSslMode => None,
            Self::Database(source) => Some(source),
            Self::Cache(source) => Some(source),
            Self::ObjectStorage(source) => Some(source),
            Self::Mailer(source) => Some(source),
        }
    }
}
