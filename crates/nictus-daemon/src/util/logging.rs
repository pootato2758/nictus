use std::{env, fs, io, io::IsTerminal, path::PathBuf};

use anyhow::Context;
use tracing_appender::{
    non_blocking::{NonBlocking, WorkerGuard},
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{EnvFilter, Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};

/// Logs `info` and above for nictus and `warn` and above for dependencies.
const DEFAULT_FILTER: &str = "warn,nictus=info";

/// The environment variable that overrides the console log filter.
const LOG_ENV: &str = "NICTUS_LOG";

/// Initializes logging to the console and to daily rotating files.
///
/// File logs are written on a dedicated worker thread, so callers don't block
/// on file I/O. If the log file cannot be set up, a warning is printed to stderr
/// and logs are only written to the console.
///
/// Set the `NICTUS_LOG` environment variable to override the console log filter,
/// which defaults to `info` for Nictus and `warn` for dependencies. Log files
/// always use `debug` for Nictus and `warn` for dependencies.
///
/// Keep the returned guard alive until the program exits. Dropping it flushes
/// the remaining file logs. It is `None` if file logging is disabled.
///
/// # Errors
///
/// Returns an error if a global subscriber has already been set.
pub fn init() -> anyhow::Result<Option<WorkerGuard>> {
    let (writer, guard) = file_writer()
        // Tracing is not initialized yet, so log to stderr directly.
        .inspect_err(|err| eprintln!("file logging disabled: {err:#}"))
        .ok()
        .unzip();

    let file_layer = writer.map(|writer| {
        fmt::layer()
            .with_ansi(false)
            .with_thread_names(true)
            .with_writer(writer)
            .with_filter(EnvFilter::new("warn,nictus=debug"))
    });

    let directives = env::var(LOG_ENV).unwrap_or_else(|_| DEFAULT_FILTER.into());
    let filter = EnvFilter::try_new(directives).unwrap_or_else(|err| {
        // Tracing is not initialized yet, so log to stderr directly
        eprintln!("invalid {LOG_ENV}, falling back to `{DEFAULT_FILTER}`: {err}");
        EnvFilter::new(DEFAULT_FILTER)
    });

    tracing_subscriber::registry()
        .with(file_layer)
        // Unlike the file layer, this blocks the caller. `stdout` is behind a global
        // lock, so a slow terminal can stall every thread that logs to it. This is
        // fine because Windows release builds only have a console when started from
        // a terminal. Set `NICTUS_LOG=off` when benchmarking to rule this out.
        .with(
            fmt::layer()
                // Don't write color codes to redirected output.
                .with_ansi(
                    io::stdout().is_terminal()
                        && env::var_os("NO_COLOR").is_none_or(|val| val.is_empty()),
                )
                .with_filter(filter),
        )
        .try_init()
        .context("failed to set up logging")?;

    Ok(guard)
}

/// Returns the directory where log files are stored.
///
/// - Debug builds: `./logs`, relative to the current working directory
/// - Windows: `%LOCALAPPDATA%\nictus\logs`
/// - Linux: `$XDG_STATE_HOME/nictus/logs`, usually `~/.local/state/nictus/logs`
///
/// # Errors
///
/// Returns an error if no suitable base directory can be determined.
fn log_dir() -> anyhow::Result<PathBuf> {
    if cfg!(debug_assertions) {
        Ok(PathBuf::from("logs"))
    } else {
        // `state_dir` returns `None` on Windows, so fall back to the local data directory.
        dirs::state_dir()
            .or_else(dirs::data_local_dir)
            .map(|dir| dir.join("nictus").join("logs"))
            .context("could not determine a directory for log files")
    }
}

/// Creates a non-blocking writer for daily rotating log files.
///
/// The writer only works while the returned guard is alive.
///
/// # Errors
///
/// Returns an error if:
/// - the log directory cannot be determined or created
/// - the log file cannot be created
fn file_writer() -> anyhow::Result<(NonBlocking, WorkerGuard)> {
    let dir = log_dir()?;
    // Otherwise `tracing-appender` prints an error on the first start.
    fs::create_dir_all(&dir)
        .with_context(|| format!("failed to create log directory `{}`", dir.display()))?;

    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("nictus")
        .filename_suffix("log")
        .max_log_files(7)
        .build(dir)
        .context("failed to create log file")?;

    // Drops log lines when the buffer is full instead of blocking the caller.
    Ok(tracing_appender::non_blocking(file))
}
