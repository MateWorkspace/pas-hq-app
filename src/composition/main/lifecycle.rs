use std::{error::Error, future::Future, io, process::ExitCode, sync::Arc, time::Duration};

use sqlx::PgPool;
use tokio::{net::TcpListener, sync::watch, time::timeout};

use super::{application, driver, infrastructure, presentation};
use crate::{
    config,
    domain::{
        contracts::utility::Logger,
        models::{AppContext, AppEnv, AppInfo, logger::Meta},
    },
};

/// Start the service and turn the outcome into an exit code.
///
/// The only place a process-level decision is made: read configuration, run, then
/// report. Everything below this is one attempt at serving, whose failure is a
/// value rather than a process exit.
pub async fn launch() -> ExitCode {
    let env = match config::env::load() {
        Ok(env) => env,
        Err(error) => {
            // No logger yet: the failure is that we could not build one.
            eprintln!("[ERROR] load configuration: {error}");
            return ExitCode::FAILURE;
        }
    };

    let logger = driver::logger(&env);
    let context = AppContext::default();

    report(
        &logger,
        &context,
        run(&env, config::app::load(), logger.clone(), shutdown_signal()).await,
    )
}

/// Run the service with an injected shutdown future. Intended for composition tests.
pub async fn launch_with(
    env: AppEnv,
    shutdown: impl Future<Output = Result<(), io::Error>> + Send + 'static,
) -> Result<(), LaunchError> {
    let logger = driver::logger(&env);
    run(&env, config::app::load(), logger, shutdown).await
}

/// Log the outcome and map it onto an exit code.
fn report(
    logger: &Arc<dyn Logger>,
    context: &AppContext,
    result: Result<(), LaunchError>,
) -> ExitCode {
    match result {
        Ok(()) => {
            logger.info(context, "composition/launch", "service stopped", None);
            ExitCode::SUCCESS
        }
        Err(error) => {
            // A stage name alone says nothing an operator can act on: the cause is in
            // the source chain. Report the whole chain once, here, instead of asking
            // every layer to repeat the same detail.
            logger.error(
                context,
                "composition/launch",
                "service failed",
                Some(&Meta::from([("reason".into(), chain(&error).into())])),
            );
            ExitCode::FAILURE
        }
    }
}

/// Render an error and every source beneath it as one readable line.
///
/// Layers wrap the same failure, so a cause already spelled out by its parent is
/// dropped: `sqlx` prefixes its source with `error returned from database:`, and
/// repeating the bare message after it adds nothing. This is diagnostic text only —
/// a rejected value or credential must never reach it, which is why the layers below
/// redact.
fn chain(error: &(dyn Error + 'static)) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut current: Option<&(dyn Error + 'static)> = Some(error);

    while let Some(error) = current {
        let message = error.to_string();
        let repeated = parts
            .last()
            .is_some_and(|previous| previous.contains(&message));
        if !repeated {
            parts.push(message);
        }
        current = error.source();
    }

    parts.join(": ")
}

/// One attempt at serving: wire, migrate, bind, serve, drain.
///
/// Written top to bottom in the order it happens. The drivers own every connection,
/// so they are built first and the pool is closed at the end of this same function —
/// which is why nothing here needs to hand a future to another function to keep it
/// alive.
async fn run(
    env: &AppEnv,
    app_info: AppInfo,
    logger: Arc<dyn Logger>,
    shutdown: impl Future<Output = Result<(), io::Error>> + Send + 'static,
) -> Result<(), LaunchError> {
    let drivers = driver::build(env, logger.clone()).await?;

    let infrastructure = infrastructure::build(&drivers, env);
    let application = application::build(infrastructure, logger.clone(), env);
    let presentation = presentation::build(&application, app_info, env);

    let serving = async {
        apply_schema(&drivers.pool).await?;
        serve(env, &logger, presentation, shutdown).await
    };

    // Close the pool whatever happened, and never let a slow close replace the
    // error that caused it.
    let result = serving.await;
    close_pool(&drivers.pool, env.shutdown_timeout, result, &logger).await
}

/// Apply schema, then seed data.
///
/// Seeds run second because they depend on the schema, and they keep their own
/// version table so schema and data evolve apart.
async fn apply_schema(pool: &PgPool) -> Result<(), LaunchError> {
    sqlx::migrate!("./database/migrations")
        .run(pool)
        .await
        .map_err(LaunchError::Migration)?;

    let mut seeds = sqlx::migrate!("./database/seeds");
    seeds.dangerous_set_table_name("schema_seeds");
    seeds.run(pool).await.map_err(LaunchError::Seed)
}

/// Bind the listener and serve until the shutdown future resolves.
///
/// The deadline bounds the **drain**, not the serving: a timeout wrapped around the
/// whole server would stop a healthy process after that many seconds of ordinary
/// work. So the server runs until the signal arrives, and only then is the wait for
/// it to finish bounded.
async fn serve(
    env: &AppEnv,
    logger: &Arc<dyn Logger>,
    presentation: presentation::Presentation,
    shutdown: impl Future<Output = Result<(), io::Error>> + Send + 'static,
) -> Result<(), LaunchError> {
    let listener = TcpListener::bind(env.http_addr)
        .await
        .map_err(LaunchError::Bind)?;
    let addr = listener.local_addr().map_err(LaunchError::Bind)?;

    logger.info(
        &AppContext::default(),
        "composition/listeners",
        "http listener bound",
        Some(&Meta::from([("http_addr".into(), addr.to_string().into())])),
    );

    // Axum drains when this watch flips, so the signal future stays in this
    // function where its outcome can still be reported.
    let (drain, mut draining) = watch::channel(());
    let server = axum::serve(listener, presentation.http).with_graceful_shutdown(async move {
        let _ = draining.changed().await;
    });
    // `with_graceful_shutdown` returns a builder; spawning needs its future.
    let mut server = tokio::spawn(server.into_future());

    /*
     * Two ways to stop serving: the server ends on its own, or the signal arrives.
     *
     * A failed signal handler is remembered rather than returned immediately, so the
     * listener is still drained instead of being dropped mid-request.
     */
    tokio::pin!(shutdown);
    let signal = tokio::select! {
        result = &mut server => return joined(result),
        signal = &mut shutdown => signal,
    };

    let _ = drain.send(());

    // Bounded, because a connection that never closes must not hang shutdown.
    match timeout(env.shutdown_timeout, &mut server).await {
        Ok(result) => {
            joined(result)?;
            // The server drained cleanly, so a signal error is the only fault left.
            signal.map_err(LaunchError::Signal)
        }
        Err(_) => {
            server.abort();
            Err(LaunchError::ShutdownTimeout)
        }
    }
}

/// Flatten a server task's outcome.
///
/// A finished server is a fault: it should only end because it was asked to. A
/// panic in the task is reported as a failure to serve rather than being lost.
fn joined(
    result: Result<Result<(), io::Error>, tokio::task::JoinError>,
) -> Result<(), LaunchError> {
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(source)) => Err(LaunchError::Serve(source)),
        Err(_) => Err(LaunchError::Stopped),
    }
}

/// Close the pool within the deadline, keeping whatever error came first.
async fn close_pool(
    pool: &PgPool,
    deadline: Duration,
    result: Result<(), LaunchError>,
    logger: &Arc<dyn Logger>,
) -> Result<(), LaunchError> {
    let closed = match timeout(deadline, pool.close()).await {
        Ok(()) => Ok(()),
        Err(_) => Err(LaunchError::ShutdownTimeout),
    };

    // A close failure is reported but cannot mask the original failure: the service
    // already failed for a reason, and that is what an operator needs to see.
    if result.is_ok()
        && let Err(error) = &closed
    {
        logger.warn(
            &AppContext::default(),
            "composition/launch",
            "the connection pool did not close cleanly",
            Some(&Meta::from([("reason".into(), error.to_string().into())])),
        );
    }

    result.and(closed)
}

async fn shutdown_signal() -> Result<(), io::Error> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut terminate = signal(SignalKind::terminate())?;
        tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        }
    }

    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await
    }
}

/// Why an attempt at serving stopped.
///
/// Every variant names the stage, so an operator reads the cause from the log line
/// without a source chain that repeats the same information.
#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("could not install shutdown signal handling")]
    Signal(#[source] io::Error),

    #[error("could not initialize infrastructure")]
    Driver(#[from] driver::DriverError),

    #[error("could not apply schema migrations")]
    Migration(#[source] sqlx::migrate::MigrateError),

    #[error("could not apply seed data")]
    Seed(#[source] sqlx::migrate::MigrateError),

    #[error("could not bind the HTTP listener")]
    Bind(#[source] io::Error),

    #[error("HTTP server failed")]
    Serve(#[source] io::Error),

    #[error("HTTP server stopped unexpectedly")]
    Stopped,

    #[error("service shutdown exceeded its deadline")]
    ShutdownTimeout,
}

#[cfg(test)]
mod tests {
    use std::{error::Error, fmt, io};

    use super::chain;

    #[derive(Debug)]
    struct Stage(&'static str);

    impl fmt::Display for Stage {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(self.0)
        }
    }

    impl Error for Stage {}

    #[derive(Debug)]
    struct Wrapped {
        message: &'static str,
        source: Box<dyn Error>,
    }

    impl fmt::Display for Wrapped {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(self.message)
        }
    }

    impl Error for Wrapped {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(self.source.as_ref())
        }
    }

    #[test]
    fn a_chain_names_every_cause() {
        let error = Wrapped {
            message: "could not initialize infrastructure",
            source: Box::new(Wrapped {
                message: "could not connect to the configured PostgreSQL database",
                source: Box::new(io::Error::other("connection refused")),
            }),
        };

        assert_eq!(
            chain(&error),
            "could not initialize infrastructure: could not connect to the configured PostgreSQL \
             database: connection refused"
        );
    }

    /// A layer that repeats its source adds no information, so it is dropped rather
    /// than printed twice. `sqlx` says `error returned from database: <message>`, then
    /// offers `<message>` again as its source.
    #[test]
    fn a_source_already_spelled_out_is_collapsed() {
        let error = Wrapped {
            message: "error returned from database: database \"pas_hq\" does not exist",
            source: Box::new(Stage("database \"pas_hq\" does not exist")),
        };

        assert_eq!(
            chain(&error),
            "error returned from database: database \"pas_hq\" does not exist"
        );
    }

    /// Identical messages are still printed once, not dropped entirely.
    #[test]
    fn distinct_causes_are_all_kept() {
        let error = Wrapped {
            message: "outer",
            source: Box::new(Stage("inner")),
        };

        assert_eq!(chain(&error), "outer: inner");
    }
}
