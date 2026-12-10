use std::{
    collections::HashMap,
    env::{self, VarError},
    error::Error,
    fmt,
    fs::File,
    io::{self, Read},
    net::SocketAddr,
    path::Path,
    str::FromStr,
    time::Duration,
};

use url::Url;

use crate::domain::models::{
    AppEnv, CacheBackend, SmtpRelay,
    logger::{Format, Level},
};

const POSTGRES_HOST: &str = "PASHQ_POSTGRES_HOST";
const POSTGRES_PORT: &str = "PASHQ_POSTGRES_PORT";
const POSTGRES_USERNAME: &str = "PASHQ_POSTGRES_USERNAME";
const POSTGRES_PASSWORD: &str = "PASHQ_POSTGRES_PASSWORD";
const POSTGRES_DATABASE: &str = "PASHQ_POSTGRES_DATABASE";
const POSTGRES_CREATE_DATABASE: &str = "PASHQ_POSTGRES_CREATE_DATABASE";
const POSTGRES_SSL_MODE: &str = "PASHQ_POSTGRES_SSL_MODE";
const POSTGRES_MAX_CONNECTIONS: &str = "PASHQ_POSTGRES_MAX_CONNECTIONS";
const POSTGRES_CONNECT_TIMEOUT: &str = "PASHQ_POSTGRES_CONNECT_TIMEOUT_MS";
const CACHE_BACKEND: &str = "PASHQ_CACHE_BACKEND";
const CACHE_MAX_CAPACITY: &str = "PASHQ_CACHE_MAX_CAPACITY";
const CACHE_INDIVIDUAL_TTL: &str = "PASHQ_CACHE_INDIVIDUAL_TTL_MS";
const CACHE_LIST_TTL: &str = "PASHQ_CACHE_LIST_TTL_MS";
const REDIS_URL: &str = "PASHQ_REDIS_URL";
const LOGGER_FORMAT: &str = "PASHQ_LOGGER_FORMAT";
const LOGGER_LEVEL: &str = "PASHQ_LOGGER_LEVEL";
const AUTH_ACCESS_SECRET: &str = "PASHQ_AUTH_ACCESS_SECRET";
const AUTH_ACCESS_TTL: &str = "PASHQ_AUTH_ACCESS_TTL_MS";
const AUTH_REFRESH_TTL: &str = "PASHQ_AUTH_REFRESH_TTL_MS";
const AUTH_BCRYPT_COST: &str = "PASHQ_AUTH_BCRYPT_COST";
const AUTH_API_KEY_CACHE_TTL: &str = "PASHQ_AUTH_API_KEY_CACHE_TTL_MS";
const HTTP_ADDR: &str = "PASHQ_HTTP_ADDR";
const SHUTDOWN_TIMEOUT: &str = "PASHQ_SHUTDOWN_TIMEOUT_MS";
const PUBLIC_API_BASE_URL: &str = "PASHQ_PUBLIC_API_BASE_URL";
const HTTP_CORS_ORIGINS: &str = "PASHQ_HTTP_CORS_ORIGINS";
const S3_URI: &str = "PASHQ_S3_URI";
const S3_ACCESS_KEY: &str = "PASHQ_S3_ACCESS_KEY";
const S3_SECRET_KEY: &str = "PASHQ_S3_SECRET_KEY";
const S3_BUCKET: &str = "PASHQ_S3_BUCKET";
const S3_REGION: &str = "PASHQ_S3_REGION";
const S3_BASE_URL: &str = "PASHQ_S3_BASE_URL_REPLACE";
const S3_AVATAR_PREFIX: &str = "PASHQ_S3_AVATAR_PREFIX";
const S3_PRODUCT_PREFIX: &str = "PASHQ_S3_PRODUCT_PREFIX";
const S3_PRESIGN_TTL: &str = "PASHQ_S3_PRESIGN_TTL_MS";
const SMTP_SERVER_0: &str = "PASHQ_SMTP_SERVER_0";
const SMTP_PORT_0: &str = "PASHQ_SMTP_PORT_0";
const SMTP_LOGIN_0: &str = "PASHQ_SMTP_LOGIN_0";
const SMTP_PASSWORD_0: &str = "PASHQ_SMTP_PASSWORD_0";
const SMTP_SERVER_1: &str = "PASHQ_SMTP_SERVER_1";
const SMTP_PORT_1: &str = "PASHQ_SMTP_PORT_1";
const SMTP_LOGIN_1: &str = "PASHQ_SMTP_LOGIN_1";
const SMTP_PASSWORD_1: &str = "PASHQ_SMTP_PASSWORD_1";
const SMTP_FROM: &str = "PASHQ_SMTP_FROM";
const EMAIL_VERIF_OTP_EXPIRY: &str = "PASHQ_EMAIL_VERIF_OTP_EXPIRY";
const EMAIL_VERIF_OTP_RESEND_AFTER: &str = "PASHQ_EMAIL_VERIF_OTP_RESEND_AFTER";
const EMAIL_VERIF_OTP_SECRET: &str = "PASHQ_EMAIL_VERIF_OTP_SECRET";
const PASSWORD_RESET_OTP_EXPIRY: &str = "PASHQ_PASSWORD_RESET_OTP_EXPIRY";
const PASSWORD_RESET_OTP_RESEND_AFTER: &str = "PASHQ_PASSWORD_RESET_OTP_RESEND_AFTER";

/// Load an optional `.env` from the working directory
pub fn load() -> Result<AppEnv, LoadError> {
    load_from_path(".env")
}

/// Same as `load`, with an explicit optional `.env` path for tooling or deployment.
pub fn load_from_path(path: impl AsRef<Path>) -> Result<AppEnv, LoadError> {
    let values = read_dotenv(path.as_ref())?;
    from_sources(&values, |name| match env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(LoadError::Variable {
            name,
            reason: "must contain valid Unicode",
        }),
    })
}

fn read_dotenv(path: &Path) -> Result<HashMap<String, String>, LoadError> {
    match File::open(path) {
        Ok(file) => parse_dotenv(file),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(source) => Err(LoadError::DotenvIo(source)),
    }
}

fn parse_dotenv(reader: impl Read) -> Result<HashMap<String, String>, LoadError> {
    dotenvy::from_read_iter(reader)
        .map(|entry| {
            entry.map_err(|error| match error {
                dotenvy::Error::Io(source) => LoadError::DotenvIo(source),
                // Parser errors may carry entire source lines, including secrets.
                _ => LoadError::DotenvSyntax,
            })
        })
        .collect()
}

fn from_sources(
    values: &HashMap<String, String>,
    process: impl Fn(&'static str) -> Result<Option<String>, LoadError>,
) -> Result<AppEnv, LoadError> {
    let get = |name: &'static str, default: Option<&str>| {
        process(name)?
            .or_else(|| values.get(name).cloned())
            .or_else(|| default.map(str::to_owned))
            .ok_or(LoadError::Variable {
                name,
                reason: "must be explicitly supplied",
            })
    };
    let nonblank = |name: &'static str, value: String| {
        if value.trim().is_empty() {
            return Err(LoadError::Variable {
                name,
                reason: "must not be blank",
            });
        }
        Ok(value)
    };
    let positive = |name: &'static str, value: String, reason: &'static str| {
        value
            .parse::<u64>()
            .ok()
            .filter(|value| *value > 0)
            .ok_or(LoadError::Variable { name, reason })
    };

    let logger_format = get(LOGGER_FORMAT, Some("plain"))?;
    let logger_format = Format::from_str(&logger_format).map_err(|_| LoadError::Variable {
        name: LOGGER_FORMAT,
        reason: "must be plain or json",
    })?;

    let logger_level = get(LOGGER_LEVEL, Some("INFO"))?;
    let logger_level = Level::from_str(&logger_level).map_err(|_| LoadError::Variable {
        name: LOGGER_LEVEL,
        reason: "must be NONE, ERROR, WARN, INFO, or DEBUG",
    })?;

    let postgres_port = get(POSTGRES_PORT, Some("5432"))?
        .parse::<u16>()
        .ok()
        .filter(|port| *port > 0)
        .ok_or(LoadError::Variable {
            name: POSTGRES_PORT,
            reason: "must be an integer from 1 to 65535",
        })?;

    let postgres_ssl_mode = get(POSTGRES_SSL_MODE, Some("prefer"))?;
    if !matches!(
        postgres_ssl_mode.as_str(),
        "disable" | "allow" | "prefer" | "require" | "verify-ca" | "verify-full"
    ) {
        return Err(LoadError::Variable {
            name: POSTGRES_SSL_MODE,
            reason: "must be disable, allow, prefer, require, verify-ca, or verify-full",
        });
    }

    // Opt-in, because a typo in the database name must not silently become a new,
    // empty database that the app then migrates and seeds.
    let postgres_create_database = flag(
        POSTGRES_CREATE_DATABASE,
        get(POSTGRES_CREATE_DATABASE, Some("false"))?,
    )?;

    let postgres_max_connections = positive(
        POSTGRES_MAX_CONNECTIONS,
        get(POSTGRES_MAX_CONNECTIONS, Some("10"))?,
        "must be a positive integer",
    )?;
    let postgres_max_connections =
        u32::try_from(postgres_max_connections).map_err(|_| LoadError::Variable {
            name: POSTGRES_MAX_CONNECTIONS,
            reason: "must fit in a 32-bit unsigned integer",
        })?;

    let cache_backend = get(CACHE_BACKEND, Some("moka"))?;
    let cache_backend =
        CacheBackend::from_str(&cache_backend).map_err(|_| LoadError::Variable {
            name: CACHE_BACKEND,
            reason: "must be moka or redis",
        })?;

    let cache_max_capacity = positive(
        CACHE_MAX_CAPACITY,
        get(CACHE_MAX_CAPACITY, Some("10000"))?,
        "must be a positive integer",
    )?;

    // Only required when the Redis backend is selected, so local Moka runs need no URL.
    let redis_url = match cache_backend {
        CacheBackend::Redis => {
            nonblank(REDIS_URL, get(REDIS_URL, Some("redis://127.0.0.1:6379"))?)?
        }
        CacheBackend::Moka => values
            .get(REDIS_URL)
            .cloned()
            .or_else(|| Some("redis://127.0.0.1:6379".to_owned()))
            .unwrap_or_default(),
    };

    let auth_access_secret = nonblank(AUTH_ACCESS_SECRET, get(AUTH_ACCESS_SECRET, None)?)?;

    let auth_bcrypt_cost = positive(
        AUTH_BCRYPT_COST,
        get(AUTH_BCRYPT_COST, Some("12"))?,
        "must be a positive integer",
    )?;
    let auth_bcrypt_cost = u32::try_from(auth_bcrypt_cost).map_err(|_| LoadError::Variable {
        name: AUTH_BCRYPT_COST,
        reason: "must fit in a 32-bit unsigned integer",
    })?;

    let postgres_connect_timeout = duration(
        POSTGRES_CONNECT_TIMEOUT,
        get(POSTGRES_CONNECT_TIMEOUT, Some("10000"))?,
    )?;
    let cache_individual_ttl = duration(
        CACHE_INDIVIDUAL_TTL,
        get(CACHE_INDIVIDUAL_TTL, Some("60000"))?,
    )?;
    let cache_list_ttl = duration(CACHE_LIST_TTL, get(CACHE_LIST_TTL, Some("10000"))?)?;
    let auth_access_ttl = duration(AUTH_ACCESS_TTL, get(AUTH_ACCESS_TTL, Some("900000"))?)?;
    let auth_refresh_ttl = duration(AUTH_REFRESH_TTL, get(AUTH_REFRESH_TTL, Some("86400000"))?)?;
    let auth_api_key_cache_ttl = duration(
        AUTH_API_KEY_CACHE_TTL,
        get(AUTH_API_KEY_CACHE_TTL, Some("60000"))?,
    )?;
    let shutdown_timeout = duration(SHUTDOWN_TIMEOUT, get(SHUTDOWN_TIMEOUT, Some("15000"))?)?;

    let http_addr = address(HTTP_ADDR, get(HTTP_ADDR, Some("0.0.0.0:8080"))?)?;
    let public_api_base_url = public_url(PUBLIC_API_BASE_URL, get(PUBLIC_API_BASE_URL, Some(""))?)?;
    let http_cors_origins = cors_origins(HTTP_CORS_ORIGINS, get(HTTP_CORS_ORIGINS, Some(""))?)?;

    let s3_uri = get(S3_URI, Some(""))?;
    let s3_enabled = !s3_uri.trim().is_empty();
    let s3_uri = if s3_enabled {
        host_url(S3_URI, s3_uri)?
    } else {
        String::new()
    };
    let required = |name: &'static str, value: String| {
        if s3_enabled && value.trim().is_empty() {
            return Err(LoadError::Variable {
                name,
                reason: "must be supplied when PASHQ_S3_URI is set",
            });
        }
        Ok(value)
    };

    let s3_access_key = required(S3_ACCESS_KEY, get(S3_ACCESS_KEY, Some(""))?)?;
    let s3_secret_key = required(S3_SECRET_KEY, get(S3_SECRET_KEY, Some(""))?)?;
    let s3_bucket = required(S3_BUCKET, get(S3_BUCKET, Some(""))?)?;

    let (s3_base_url_replace, s3_base_prefix) = base_url(S3_BASE_URL, get(S3_BASE_URL, Some(""))?)?;

    let s3_avatar_prefix = folder(S3_AVATAR_PREFIX, get(S3_AVATAR_PREFIX, Some("avatars"))?)?;
    let s3_product_prefix = folder(S3_PRODUCT_PREFIX, get(S3_PRODUCT_PREFIX, Some("products"))?)?;

    let relay = |server_name: &'static str,
                 port_name: &'static str,
                 login_name: &'static str,
                 password_name: &'static str|
     -> Result<Option<SmtpRelay>, LoadError> {
        let server = get(server_name, Some(""))?;
        if server.trim().is_empty() {
            return Ok(None);
        }

        let port = get(port_name, Some("587"))?
            .parse::<u16>()
            .ok()
            .filter(|port| *port > 0)
            .ok_or(LoadError::Variable {
                name: port_name,
                reason: "must be an integer from 1 to 65535",
            })?;
        let login = nonblank(login_name, get(login_name, Some(""))?)?;
        let password = get(password_name, Some(""))?;
        if password.is_empty() {
            return Err(LoadError::Variable {
                name: password_name,
                reason: "must be supplied when the relay has a server",
            });
        }

        Ok(Some(SmtpRelay {
            server: server.trim().to_owned(),
            port,
            login,
            password,
        }))
    };

    let primary = relay(SMTP_SERVER_0, SMTP_PORT_0, SMTP_LOGIN_0, SMTP_PASSWORD_0)?;
    let fallback = relay(SMTP_SERVER_1, SMTP_PORT_1, SMTP_LOGIN_1, SMTP_PASSWORD_1)?;
    if primary.is_none() && fallback.is_some() {
        return Err(LoadError::Variable {
            name: SMTP_SERVER_0,
            reason: "must be supplied when the fallback relay is configured",
        });
    }

    let smtp_relays: Vec<SmtpRelay> = primary.into_iter().chain(fallback).collect();

    let smtp_from = if smtp_relays.is_empty() {
        get(SMTP_FROM, Some(""))?
    } else {
        mailbox(SMTP_FROM, get(SMTP_FROM, Some(""))?)?
    };

    let email_verif_otp_expiry = human_duration(
        EMAIL_VERIF_OTP_EXPIRY,
        get(EMAIL_VERIF_OTP_EXPIRY, Some("5m"))?,
    )?;
    let email_verif_otp_resend_after = human_duration(
        EMAIL_VERIF_OTP_RESEND_AFTER,
        get(EMAIL_VERIF_OTP_RESEND_AFTER, Some("20s"))?,
    )?;
    if email_verif_otp_resend_after >= email_verif_otp_expiry {
        return Err(LoadError::Variable {
            name: EMAIL_VERIF_OTP_RESEND_AFTER,
            reason: "must be shorter than the OTP expiry",
        });
    }

    let email_verif_otp_secret = if smtp_relays.is_empty() {
        get(EMAIL_VERIF_OTP_SECRET, Some(""))?
    } else {
        nonblank(
            EMAIL_VERIF_OTP_SECRET,
            get(EMAIL_VERIF_OTP_SECRET, Some(""))?,
        )?
    };

    let password_reset_otp_expiry = human_duration(
        PASSWORD_RESET_OTP_EXPIRY,
        get(PASSWORD_RESET_OTP_EXPIRY, Some("10m"))?,
    )?;
    let password_reset_otp_resend_after = human_duration(
        PASSWORD_RESET_OTP_RESEND_AFTER,
        get(PASSWORD_RESET_OTP_RESEND_AFTER, Some("30s"))?,
    )?;
    if password_reset_otp_resend_after >= password_reset_otp_expiry {
        return Err(LoadError::Variable {
            name: PASSWORD_RESET_OTP_RESEND_AFTER,
            reason: "must be shorter than the password-reset expiry",
        });
    }

    Ok(AppEnv {
        logger_format,
        logger_level,
        postgres_host: nonblank(POSTGRES_HOST, get(POSTGRES_HOST, Some("127.0.0.1"))?)?,
        postgres_port,
        postgres_username: nonblank(POSTGRES_USERNAME, get(POSTGRES_USERNAME, None)?)?,
        postgres_password: get(POSTGRES_PASSWORD, None)?,
        postgres_database: nonblank(POSTGRES_DATABASE, get(POSTGRES_DATABASE, Some("pas_hq"))?)?,
        postgres_create_database,
        postgres_ssl_mode,
        postgres_max_connections,
        postgres_connect_timeout,
        cache_backend,
        cache_max_capacity,
        cache_individual_ttl,
        cache_list_ttl,
        redis_url,
        auth_access_secret,
        auth_access_ttl,
        auth_refresh_ttl,
        auth_bcrypt_cost,
        auth_api_key_cache_ttl,
        smtp_relays,
        smtp_from,
        email_verif_otp_expiry,
        email_verif_otp_resend_after,
        email_verif_otp_secret,
        password_reset_otp_expiry,
        password_reset_otp_resend_after,
        http_addr,
        shutdown_timeout,
        public_api_base_url,
        http_cors_origins,
        s3_uri,
        s3_access_key,
        s3_secret_key,
        s3_bucket: bucket_name(s3_bucket)?,
        s3_region: nonblank(S3_REGION, get(S3_REGION, Some("us-east-1"))?)?,
        s3_base_url_replace,
        s3_base_prefix,
        s3_avatar_prefix,
        s3_product_prefix,
        s3_presign_ttl: duration(S3_PRESIGN_TTL, get(S3_PRESIGN_TTL, Some("3600000"))?)?,
    })
}

/// An optional absolute public URL with an optional path, such as a gateway base.
fn public_url(name: &'static str, value: String) -> Result<String, LoadError> {
    if value.trim().is_empty() {
        return Ok(String::new());
    }

    let parsed = Url::parse(value.trim()).map_err(|_| LoadError::Variable {
        name,
        reason: "must be an absolute http(s) URL such as https://example.test/api",
    })?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str().is_none()
        || parsed.cannot_be_a_base()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(LoadError::Variable {
            name,
            reason: "must be an absolute http(s) URL such as https://example.test/api",
        });
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(LoadError::Variable {
            name,
            reason: "must not carry a query or fragment",
        });
    }

    Ok(parsed.as_str().trim_end_matches('/').to_owned())
}

/// A comma-separated list of exact browser origins, normalised to scheme + host.
fn cors_origins(name: &'static str, value: String) -> Result<Vec<String>, LoadError> {
    let mut origins = Vec::new();
    for raw in value.split(',') {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }

        let parsed = Url::parse(raw).map_err(|_| LoadError::Variable {
            name,
            reason: "must be comma-separated absolute origins such as https://example.test",
        })?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || parsed.path() != "/"
            || parsed.query().is_some()
            || parsed.fragment().is_some()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            return Err(LoadError::Variable {
                name,
                reason: "must be comma-separated absolute origins such as https://example.test",
            });
        }

        let origin = parsed.origin().ascii_serialization();
        if !origins.contains(&origin) {
            origins.push(origin);
        }
    }
    Ok(origins)
}

/// Parse a strict boolean flag.
///
/// Only `true` and `false` are accepted: a typo such as `yes` or `1` must fail the
/// load rather than silently pick a default for something that changes provisioning.
fn flag(name: &'static str, value: String) -> Result<bool, LoadError> {
    match value.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(LoadError::Variable {
            name,
            reason: "must be true or false",
        }),
    }
}

/// A folder inside the bucket.
///
/// Leading and trailing slashes are dropped so the adapter can join with one
/// separator; an empty result is a deployment mistake rather than "the bucket root",
/// because an object with no folder is impossible to triage by hand.
fn folder(name: &'static str, value: String) -> Result<String, LoadError> {
    let value = value.trim_matches('/').to_owned();
    if value.is_empty() {
        return Err(LoadError::Variable {
            name,
            reason: "must name a folder such as avatars",
        });
    }
    Ok(value)
}

/// Validate an S3 bucket name.
///
/// Checked at startup rather than at the first upload: S3 rules forbid underscores
/// and capitals, and S3 refuses such a name with a message that reads like a
/// network fault. A deployment should find out before it serves a request.
fn bucket_name(value: String) -> Result<String, LoadError> {
    // Empty is the disabled case; the store is never built, so no name is needed.
    if value.is_empty() {
        return Ok(value);
    }

    let length_ok = (3..=63).contains(&value.len());
    let chars_ok = value.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
    });
    let ends_ok = |character: Option<char>| matches!(character, Some(character) if character.is_ascii_alphanumeric());

    if !length_ok || !chars_ok || !ends_ok(value.chars().next()) || !ends_ok(value.chars().last()) {
        return Err(LoadError::Variable {
            name: S3_BUCKET,
            reason: "must be 3-63 lowercase letters, digits, or hyphens, starting and ending \
                     alphanumeric",
        });
    }

    Ok(value)
}

fn host_url(name: &'static str, value: String) -> Result<String, LoadError> {
    let parsed = Url::parse(value.trim()).map_err(|_| LoadError::Variable {
        name,
        reason: "must be an absolute http(s) URL such as http://127.0.0.1:9000",
    })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(LoadError::Variable {
            name,
            reason: "must use http or https",
        });
    }
    if parsed.host_str().is_none() || parsed.cannot_be_a_base() {
        return Err(LoadError::Variable {
            name,
            reason: "must be an absolute http(s) URL such as http://127.0.0.1:9000",
        });
    }
    if parsed.path() != "/" || parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(LoadError::Variable {
            name,
            reason: "must not carry a path, query, or fragment",
        });
    }
    Ok(parsed.origin().ascii_serialization())
}

fn base_url(name: &'static str, value: String) -> Result<(String, String), LoadError> {
    // Empty is the disabled case, same as an absent uri.
    if value.trim().is_empty() {
        return Ok((String::new(), String::new()));
    }

    let parsed = Url::parse(value.trim()).map_err(|_| LoadError::Variable {
        name,
        reason: "must be an absolute http(s) URL such as https://example.test/storage",
    })?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(LoadError::Variable {
            name,
            reason: "must be an absolute http(s) URL such as https://example.test/storage",
        });
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(LoadError::Variable {
            name,
            reason: "must not carry a query or fragment",
        });
    }
    Ok((
        parsed.origin().ascii_serialization(),
        parsed.path().trim_end_matches('/').to_owned(),
    ))
}

fn duration(name: &'static str, value: String) -> Result<Duration, LoadError> {
    let millis = value
        .parse::<u64>()
        .ok()
        .filter(|millis| *millis > 0)
        .ok_or(LoadError::Variable {
            name,
            reason: "must be a positive integer number of milliseconds",
        })?;
    Ok(Duration::from_millis(millis))
}

/// Parse a short human duration such as `5m` or `20s`.
///
/// The email-verification settings are read by a person tuning a deployment, so
/// they use the unit the value is naturally written in rather than milliseconds.
fn human_duration(name: &'static str, value: String) -> Result<Duration, LoadError> {
    let value = value.trim();
    let (number, multiplier) = if let Some(number) = value.strip_suffix("ms") {
        (number, 1_u64)
    } else if let Some(number) = value.strip_suffix('s') {
        (number, 1_000)
    } else if let Some(number) = value.strip_suffix('m') {
        (number, 60_000)
    } else if let Some(number) = value.strip_suffix('h') {
        (number, 3_600_000)
    } else {
        return Err(LoadError::Variable {
            name,
            reason: "must use a duration such as 30s, 5m, or 1h",
        });
    };

    let millis = number
        .parse::<u64>()
        .ok()
        .filter(|number| *number > 0)
        .and_then(|number| number.checked_mul(multiplier))
        .ok_or(LoadError::Variable {
            name,
            reason: "must be a positive duration such as 30s, 5m, or 1h",
        })?;

    Ok(Duration::from_millis(millis))
}

/// A display mailbox, checked before the mailer is built.
fn mailbox(name: &'static str, value: String) -> Result<String, LoadError> {
    let value = value.trim();
    let mut parts = value.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();

    if local.is_empty()
        || domain.is_empty()
        || parts.next().is_some()
        || value.chars().any(char::is_whitespace)
        || !domain.contains('.')
    {
        return Err(LoadError::Variable {
            name,
            reason: "must be an email address such as noreply@example.com",
        });
    }

    Ok(value.to_owned())
}

fn address(name: &'static str, value: String) -> Result<SocketAddr, LoadError> {
    value
        .parse::<SocketAddr>()
        .map_err(|_| LoadError::Variable {
            name,
            reason: "must be a socket address such as 0.0.0.0:8080",
        })
}

/// Configuration errors never carry rejected values or raw `.env` source lines.
#[derive(Debug)]
pub enum LoadError {
    DotenvIo(io::Error),
    DotenvSyntax,
    Variable {
        name: &'static str,
        reason: &'static str,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DotenvIo(_) => formatter.write_str("could not read the environment file"),
            Self::DotenvSyntax => formatter.write_str("environment file contains an invalid entry"),
            Self::Variable { name, reason } => write!(formatter, "{name} {reason}"),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::DotenvIo(source) => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> HashMap<String, String> {
        HashMap::from([
            (POSTGRES_USERNAME.to_owned(), "user".to_owned()),
            (POSTGRES_PASSWORD.to_owned(), "secret".to_owned()),
            (AUTH_ACCESS_SECRET.to_owned(), "secret".to_owned()),
        ])
    }

    fn parse(values: &HashMap<String, String>) -> Result<AppEnv, LoadError> {
        from_sources(values, |_| Ok(None))
    }

    fn expect_error(values: &HashMap<String, String>) -> LoadError {
        match parse(values) {
            Ok(_) => panic!("configuration should be rejected"),
            Err(error) => error,
        }
    }

    fn s3(values: &mut HashMap<String, String>) {
        values.extend([
            (S3_URI.to_owned(), "http://127.0.0.1:9000".to_owned()),
            (
                S3_BASE_URL.to_owned(),
                "https://gateway.test/storage".to_owned(),
            ),
            (S3_ACCESS_KEY.to_owned(), "key".to_owned()),
            (S3_SECRET_KEY.to_owned(), "secret".to_owned()),
            (S3_BUCKET.to_owned(), "pas-hq".to_owned()),
        ]);
    }

    /// Storage is optional: a deployment without it starts and simply has no
    /// avatars, so the fields stay empty rather than failing the load.
    #[test]
    fn object_storage_is_disabled_when_unconfigured() {
        let env = parse(&base()).expect("default configuration");

        assert!(!env.s3_enabled());
        assert!(env.s3_uri.is_empty());
        assert!(env.s3_base_prefix.is_empty());
    }

    /// A base URL is split because the two halves are used at different moments:
    /// the endpoint is signed against, the prefix is prepended afterwards. Putting
    /// the prefix in the endpoint would sign a path S3 never receives.
    #[test]
    fn a_public_base_is_split_into_endpoint_and_prefix() {
        let mut values = base();
        s3(&mut values);

        let env = parse(&values).expect("configured storage");

        assert!(env.s3_enabled());
        assert_eq!(env.s3_uri, "http://127.0.0.1:9000");
        assert_eq!(env.s3_base_url_replace, "https://gateway.test");
        assert_eq!(env.s3_base_prefix, "/storage");
        assert_eq!(env.s3_bucket, "pas-hq");
        assert_eq!(env.s3_avatar_prefix, "avatars");
        assert_eq!(env.s3_region, "us-east-1");
        assert_eq!(env.s3_presign_ttl, Duration::from_millis(3_600_000));
    }

    #[test]
    fn a_public_base_without_a_path_has_no_prefix() {
        let mut values = base();
        s3(&mut values);
        values.insert(S3_BASE_URL.to_owned(), "https://gateway.test".to_owned());

        let env = parse(&values).expect("configured storage");
        assert_eq!(env.s3_base_prefix, "");
    }

    #[test]
    fn private_endpoint_rejects_a_path() {
        let mut values = base();
        s3(&mut values);
        values.insert(S3_URI.to_owned(), "http://127.0.0.1:9000/pas-hq".to_owned());

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable { name: S3_URI, .. }
        ));
    }

    /// S3 refuses an underscore with a message that reads like a network fault,
    /// so the name is checked at startup instead.
    #[test]
    fn a_bucket_name_must_be_s3_valid() {
        let mut values = base();
        s3(&mut values);
        values.insert(S3_BUCKET.to_owned(), "pas_hq".to_owned());

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: S3_BUCKET,
                ..
            }
        ));
    }

    #[test]
    fn storing_requires_every_secret() {
        let mut values = base();
        s3(&mut values);
        values.remove(S3_SECRET_KEY);

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: S3_SECRET_KEY,
                ..
            }
        ));
    }

    #[test]
    fn database_creation_is_opt_in() {
        let mut values = base();
        values.insert(POSTGRES_CREATE_DATABASE.to_owned(), "true".to_owned());

        let env = parse(&values).expect("explicitly enabled creation");
        assert!(env.postgres_create_database);
    }

    #[test]
    fn a_flag_only_accepts_true_or_false() {
        let mut values = base();
        values.insert(POSTGRES_CREATE_DATABASE.to_owned(), "yes".to_owned());

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: POSTGRES_CREATE_DATABASE,
                ..
            }
        ));

        let mut values = base();
        values.insert(POSTGRES_CREATE_DATABASE.to_owned(), "false".to_owned());
        assert!(
            !parse(&values)
                .expect("explicitly disabled")
                .postgres_create_database
        );
    }

    #[test]
    fn defaults_are_typed_and_bounded() {
        let env = parse(&base()).expect("default configuration");

        assert_eq!(env.logger_format, Format::Plain);
        assert_eq!(env.logger_level, Level::Info);
        assert_eq!(env.postgres_port, 5432);
        assert_eq!(env.postgres_ssl_mode, "prefer");
        assert_eq!(env.postgres_max_connections, 10);
        assert_eq!(env.postgres_database, "pas_hq");
        // Provisioning is manual unless a deployment opts in; a typo must not become
        // a new empty database.
        assert!(!env.postgres_create_database);
        assert_eq!(env.cache_backend, CacheBackend::Moka);
        assert_eq!(env.cache_max_capacity, 10_000);
        assert_eq!(env.auth_bcrypt_cost, 12);
        assert_eq!(env.http_addr, "0.0.0.0:8080".parse().expect("http addr"));
        assert_eq!(env.auth_access_ttl, Duration::from_millis(900_000));
        assert_eq!(env.auth_refresh_ttl, Duration::from_millis(86_400_000));
        assert_eq!(env.cache_individual_ttl, Duration::from_millis(60_000));
        assert_eq!(env.cache_list_ttl, Duration::from_millis(10_000));
        assert_eq!(env.shutdown_timeout, Duration::from_millis(15_000));
    }

    #[test]
    fn process_values_override_file_values() {
        let mut values = base();
        values.insert(POSTGRES_HOST.to_owned(), "file-host".to_owned());

        let env = from_sources(&values, |name| match name {
            POSTGRES_HOST => Ok(Some("process-host".to_owned())),
            _ => Ok(None),
        })
        .expect("overridden configuration");

        assert_eq!(env.postgres_host, "process-host");
    }

    #[test]
    fn a_redis_backend_requires_a_url() {
        let mut values = base();
        values.insert(CACHE_BACKEND.to_owned(), "redis".to_owned());
        values.insert(REDIS_URL.to_owned(), "  ".to_owned());

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: REDIS_URL,
                ..
            }
        ));
    }

    #[test]
    fn invalid_values_report_only_names_and_safe_reasons() {
        let mut values = base();
        values.insert(POSTGRES_PORT.to_owned(), "0".to_owned());
        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: POSTGRES_PORT,
                ..
            }
        ));

        let mut values = base();
        values.insert(CACHE_BACKEND.to_owned(), "memcached".to_owned());
        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: CACHE_BACKEND,
                ..
            }
        ));

        let mut values = base();
        values.insert(LOGGER_LEVEL.to_owned(), "LOUD".to_owned());
        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: LOGGER_LEVEL,
                ..
            }
        ));

        let mut values = base();
        values.insert(HTTP_ADDR.to_owned(), "not-an-address".to_owned());
        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: HTTP_ADDR,
                ..
            }
        ));
    }

    #[test]
    fn a_blank_access_secret_is_rejected() {
        let mut values = base();
        values.insert(AUTH_ACCESS_SECRET.to_owned(), "   ".to_owned());

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: AUTH_ACCESS_SECRET,
                ..
            }
        ));
    }

    fn smtp(values: &mut HashMap<String, String>) {
        values.extend([
            (SMTP_SERVER_0.to_owned(), "smtp.example.test".to_owned()),
            (SMTP_PORT_0.to_owned(), "587".to_owned()),
            (SMTP_LOGIN_0.to_owned(), "login".to_owned()),
            (SMTP_PASSWORD_0.to_owned(), "password".to_owned()),
            (SMTP_FROM.to_owned(), "noreply@example.test".to_owned()),
            (EMAIL_VERIF_OTP_SECRET.to_owned(), "otp-secret".to_owned()),
        ]);
    }

    #[test]
    fn email_verification_is_optional_and_typed_when_configured() {
        let env = parse(&base()).expect("default configuration");
        assert!(!env.email_verification_enabled());
        assert_eq!(env.email_verif_otp_expiry, Duration::from_secs(300));
        assert_eq!(env.email_verif_otp_resend_after, Duration::from_secs(20));
        assert_eq!(env.password_reset_otp_expiry, Duration::from_secs(600));
        assert_eq!(env.password_reset_otp_resend_after, Duration::from_secs(30));

        let mut values = base();
        smtp(&mut values);
        let env = parse(&values).expect("configured mailer");
        assert!(env.email_verification_enabled());
        assert_eq!(env.smtp_relays.len(), 1);
        assert_eq!(env.smtp_from, "noreply@example.test");
        assert_eq!(env.email_verif_otp_secret, "otp-secret");
    }

    #[test]
    fn an_empty_second_relay_disables_the_fallback() {
        let mut values = base();
        smtp(&mut values);
        values.insert(SMTP_SERVER_1.to_owned(), String::new());

        let env = parse(&values).expect("no fallback");
        assert_eq!(env.smtp_relays.len(), 1);
    }

    #[test]
    fn a_configured_relay_requires_its_secret_and_from_address() {
        let mut values = base();
        smtp(&mut values);
        values.remove(EMAIL_VERIF_OTP_SECRET);
        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: EMAIL_VERIF_OTP_SECRET,
                ..
            }
        ));

        let mut values = base();
        smtp(&mut values);
        values.insert(SMTP_FROM.to_owned(), "not-an-email".to_owned());
        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: SMTP_FROM,
                ..
            }
        ));
    }

    #[test]
    fn a_resend_interval_must_be_shorter_than_the_code_lifetime() {
        let mut values = base();
        smtp(&mut values);
        values.insert(EMAIL_VERIF_OTP_EXPIRY.to_owned(), "20s".to_owned());
        values.insert(EMAIL_VERIF_OTP_RESEND_AFTER.to_owned(), "20s".to_owned());

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: EMAIL_VERIF_OTP_RESEND_AFTER,
                ..
            }
        ));
    }

    #[test]
    fn a_password_reset_resend_interval_must_be_shorter_than_the_code_lifetime() {
        let mut values = base();
        values.insert(PASSWORD_RESET_OTP_EXPIRY.to_owned(), "30s".to_owned());
        values.insert(PASSWORD_RESET_OTP_RESEND_AFTER.to_owned(), "30s".to_owned());

        assert!(matches!(
            expect_error(&values),
            LoadError::Variable {
                name: PASSWORD_RESET_OTP_RESEND_AFTER,
                ..
            }
        ));
    }

    #[test]
    fn human_durations_accept_seconds_minutes_and_hours() {
        assert_eq!(
            human_duration(EMAIL_VERIF_OTP_EXPIRY, "20s".into()).unwrap(),
            Duration::from_secs(20)
        );
        assert_eq!(
            human_duration(EMAIL_VERIF_OTP_EXPIRY, "5m".into()).unwrap(),
            Duration::from_secs(300)
        );
        assert_eq!(
            human_duration(EMAIL_VERIF_OTP_EXPIRY, "1h".into()).unwrap(),
            Duration::from_secs(3_600)
        );
        assert!(human_duration(EMAIL_VERIF_OTP_EXPIRY, "0s".into()).is_err());
        assert!(human_duration(EMAIL_VERIF_OTP_EXPIRY, "five minutes".into()).is_err());
    }

    #[test]
    fn the_public_api_base_keeps_its_path_and_drops_a_trailing_slash() {
        assert_eq!(
            public_url(PUBLIC_API_BASE_URL, " https://gateway.test/api/ ".into()).unwrap(),
            "https://gateway.test/api"
        );
        assert_eq!(public_url(PUBLIC_API_BASE_URL, "".into()).unwrap(), "");
        assert!(public_url(PUBLIC_API_BASE_URL, "gateway.test/api".into()).is_err());
    }

    #[test]
    fn cors_origins_are_normalised_and_deduplicated() {
        let origins = cors_origins(
            HTTP_CORS_ORIGINS,
            "https://pas.dhonan.my.id, http://localhost:12836, https://pas.dhonan.my.id/".into(),
        )
        .unwrap();
        assert_eq!(
            origins,
            vec!["https://pas.dhonan.my.id", "http://localhost:12836"]
        );
        assert!(cors_origins(HTTP_CORS_ORIGINS, "https://example.test/path".into()).is_err());
    }

    #[test]
    fn errors_do_not_render_secret_values() {
        let values = HashMap::from([(
            POSTGRES_PASSWORD.to_owned(),
            "super-secret-password".to_owned(),
        )]);
        let error = expect_error(&values);

        assert!(!error.to_string().contains("super-secret-password"));
        assert!(matches!(
            error,
            LoadError::Variable {
                name: AUTH_ACCESS_SECRET,
                ..
            }
        ));
    }
}
