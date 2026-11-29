use std::{error::Error, fmt, io, str::FromStr, sync::Arc};

use aws_credential_types::Credentials;
use aws_sdk_s3::{Client as S3Client, config::Region};
use sqlx::{
    ConnectOptions, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};

use crate::{
    domain::{
        contracts::caching::Cache,
        contracts::utility::Logger,
        models::{AppEnv, CacheBackend},
    },
    infrastructure::{
        caching::{MokaCache, RedisCache},
        utility::logger::WriterLogger,
    },
};

/// Structured stdout logger driven by the configured format and level.
pub fn logger(env: &AppEnv) -> Arc<dyn Logger> {
    Arc::new(WriterLogger::new(
        io::stdout(),
        env.logger_format,
        env.logger_level,
    ))
}

/// Every connection to the outside world, built once at startup.
///
/// A driver owns the *transport* — a pool, a cache client, an object-storage
/// client — and nothing about how it is used. Infrastructure composes those into
/// adapters, which is why choosing Moka or Redis, or resolving MinIO credentials,
/// belongs here rather than in the adapter that happens to consume the result.
pub struct Drivers {
    pub logger: Arc<dyn Logger>,
    pub pool: PgPool,
    pub cache: Arc<dyn Cache>,
    /// Object storage, or `None` when unconfigured. `None` is a supported state, so
    /// infra selects the disabled adapter rather than failing startup.
    pub object_storage: Option<ObjectStorageClient>,
}

/// The two endpoints object storage needs, resolved by the driver.
///
/// They are deliberately separate SDK clients and not interchangeable: writes go
/// through the private endpoint, while read URLs are signed against the public
/// base so a browser can reach them. A signature covers the path and `Host` it was
/// made for, which is why the public client is configured with the base **without**
/// its path prefix — the prefix is applied to the signed URL afterwards, because
/// MinIO validates the path it actually receives.
#[derive(Clone)]
pub struct ObjectStorageClient {
    /// Private endpoint: reads, writes, and deletes.
    pub client: S3Client,
    /// Public base: signs only. Never used for a request.
    pub signer: S3Client,
}

pub async fn build(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Drivers, DriverError> {
    let pool = connect(env).await?;
    let cache = cache(env, logger.clone()).await?;
    let object_storage = object_storage(env);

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
///
/// The choice is configuration, so it lives with the other drivers: an adapter
/// should not know which backend it is running on.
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
fn object_storage(env: &AppEnv) -> Option<ObjectStorageClient> {
    if !env.minio_enabled() {
        return None;
    }

    let credentials = Credentials::new(
        env.minio_access_key.clone(),
        env.minio_secret_key.clone(),
        None,
        None,
        "pas-hq-app",
    );

    Some(ObjectStorageClient {
        client: s3_client(&env.minio_uri, &env.minio_region, &credentials),
        signer: s3_client(&env.minio_base_url, &env.minio_region, &credentials),
    })
}

/// One SDK client pointed at `endpoint`, with path-style addressing.
///
/// MinIO serves buckets as path segments (`host/bucket/key`), so virtual-hosted
/// addressing would produce `bucket.host/key` and fail DNS.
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
}

impl fmt::Display for DriverError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSslMode => formatter.write_str("PostgreSQL SSL mode is invalid"),
            Self::Database(_) => formatter.write_str("could not initialize the PostgreSQL pool"),
            Self::Cache(_) => formatter.write_str("could not initialize the Redis cache"),
        }
    }
}

impl Error for DriverError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidSslMode => None,
            Self::Database(source) => Some(source),
            Self::Cache(source) => Some(source),
        }
    }
}
