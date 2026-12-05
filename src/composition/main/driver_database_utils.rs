//! PostgreSQL provisioning for the driver.
//!
//! The database is normally created by the deployment. When a deployment opts in with
//! `PASHQ_POSTGRES_CREATE_DATABASE`, startup creates it instead of failing on the
//! connection, so a fresh environment needs no manual `CREATE DATABASE` step.

use std::{error::Error, time::Duration};

use sqlx::{
    Connection, PgConnection, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

/// Databases that always exist, tried in order to run `CREATE DATABASE`.
///
/// `CREATE DATABASE` cannot run inside a transaction and cannot run while connected
/// to the database being created, so it needs one of these as the entry point.
const MAINTENANCE_DATABASES: [&str; 2] = ["postgres", "template1"];

/// Open the configured database, creating it first when `create` is set and it is
/// absent. Returns `true` when this call created the database.
pub(super) async fn pool(
    base: &PgConnectOptions,
    database: &str,
    create: bool,
    max_connections: u32,
    acquire_timeout: Duration,
) -> Result<(PgPool, bool), DatabaseError> {
    match open(base, database, max_connections, acquire_timeout).await {
        Ok(pool) => Ok((pool, false)),
        Err(error) if create && missing(&error) => {
            create_database(base, database).await?;
            let pool = open(base, database, max_connections, acquire_timeout)
                .await
                .map_err(DatabaseError::Connect)?;
            Ok((pool, true))
        }
        // Without the opt-in a missing database is exactly the loud failure a
        // deployment expects; a typo must not silently become a new empty database.
        Err(error) => Err(DatabaseError::Connect(error)),
    }
}

/// Build one pool for `database`, letting the pool own reconnection attempts.
async fn open(
    base: &PgConnectOptions,
    database: &str,
    max_connections: u32,
    acquire_timeout: Duration,
) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(acquire_timeout)
        .connect_with(base.clone().database(database))
        .await
}

/// True when the connection failed because the database does not exist (`3D000`).
fn missing(error: &sqlx::Error) -> bool {
    sqlstate(error).as_deref() == Some("3D000")
}

/// True when the database appeared between our check and the create (`42P04`), which
/// is what a parallel replica produces and is not a failure.
fn duplicate(error: &sqlx::Error) -> bool {
    sqlstate(error).as_deref() == Some("42P04")
}

/// The SQLSTATE of a driver error, when the backend reported one.
fn sqlstate(error: &sqlx::Error) -> Option<std::borrow::Cow<'_, str>> {
    error.as_database_error()?.code()
}

/// Run `CREATE DATABASE` from a maintenance database.
async fn create_database(base: &PgConnectOptions, database: &str) -> Result<(), DatabaseError> {
    let mut last = None;

    for maintenance in MAINTENANCE_DATABASES {
        let mut connection =
            match PgConnection::connect_with(&base.clone().database(maintenance)).await {
                Ok(connection) => connection,
                Err(error) => {
                    last = Some(error);
                    continue;
                }
            };

        let result = sqlx::raw_sql(sqlx::AssertSqlSafe(create_statement(database)))
            .execute(&mut connection)
            .await;

        // Closing is best effort: the outcome that matters is already decided.
        let _ = connection.close().await;

        return match result {
            Ok(_) => Ok(()),
            Err(error) if duplicate(&error) => Ok(()),
            Err(error) => Err(DatabaseError::Create(error)),
        };
    }

    Err(DatabaseError::Create(
        last.expect("at least one maintenance database is tried"),
    ))
}

/// The `CREATE DATABASE` statement for `database`.
///
/// The identifier is quoted with the doubled-quote escaping PostgreSQL requires,
/// because an identifier cannot travel as a bound parameter. The name comes from
/// operator configuration rather than a request, so quoting is the whole guard.
fn create_statement(database: &str) -> String {
    format!("CREATE DATABASE \"{}\"", database.replace('"', "\"\""))
}

/// The configured database could not be opened or created.
#[derive(Debug)]
pub enum DatabaseError {
    Connect(sqlx::Error),
    Create(sqlx::Error),
}

impl std::fmt::Display for DatabaseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Connect(_) => {
                formatter.write_str("could not connect to the configured PostgreSQL database")
            }
            Self::Create(_) => formatter.write_str(
                "could not create the configured PostgreSQL database; create it manually or \
                 grant the role CREATEDB",
            ),
        }
    }
}

impl Error for DatabaseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Connect(source) | Self::Create(source) => Some(source),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{borrow::Cow, error::Error, fmt};

    use sqlx::{Error as SqlxError, error::ErrorKind};

    use super::{create_statement, duplicate, missing};

    /// A driver error that reports one SQLSTATE, so the classifiers can be exercised
    /// without a live PostgreSQL.
    #[derive(Debug)]
    struct SqlState(&'static str);

    impl fmt::Display for SqlState {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("simulated database error")
        }
    }

    impl Error for SqlState {}

    impl sqlx::error::DatabaseError for SqlState {
        fn message(&self) -> &str {
            "simulated database error"
        }

        fn code(&self) -> Option<Cow<'_, str>> {
            Some(Cow::Borrowed(self.0))
        }

        fn as_error(&self) -> &(dyn Error + Send + Sync + 'static) {
            self
        }

        fn as_error_mut(&mut self) -> &mut (dyn Error + Send + Sync + 'static) {
            self
        }

        fn into_error(self: Box<Self>) -> Box<dyn Error + Send + Sync + 'static> {
            self
        }

        fn kind(&self) -> ErrorKind {
            ErrorKind::Other
        }
    }

    fn database_error(code: &'static str) -> SqlxError {
        SqlxError::Database(Box::new(SqlState(code)))
    }

    #[test]
    fn a_missing_database_is_recognized() {
        assert!(missing(&database_error("3D000")));
        assert!(!missing(&database_error("28P01")));
        assert!(!missing(&SqlxError::PoolTimedOut));
    }

    #[test]
    fn a_duplicate_database_is_success() {
        assert!(duplicate(&database_error("42P04")));
        assert!(!duplicate(&database_error("42501")));
    }

    /// The name is quoted, and an embedded quote is doubled rather than allowed to
    /// break out of the identifier.
    #[test]
    fn the_create_statement_quotes_the_identifier() {
        assert_eq!(create_statement("pas_hq"), "CREATE DATABASE \"pas_hq\"");
        assert_eq!(create_statement("a\"b"), "CREATE DATABASE \"a\"\"b\"");
    }
}
