use prehnite_shared::path::log_dir;
use std::path::Path;
use std::sync::OnceLock;
use tracing::Level;
use tracing_appender::rolling;
use tracing_subscriber::fmt::writer::MakeWriterExt;
use tracing_subscriber::{EnvFilter, Registry};

use prehnite_initializer::{PreInitializer, register_pre_init};
use rolling::InitError;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::reload::Handle;
use tracing_subscriber::util::SubscriberInitExt;

const ERROR_LOG_FILE_LEVEL: Level = Level::ERROR;
const INFO_LOG_FILE_LEVEL: Level = Level::INFO;
const STDOUT_LOG_LEVEL: Level = Level::TRACE;
const STDERR_LOG_LEVEL: Level = Level::WARN;
const DEBUG_LOG_FILE_LEVEL: Level = Level::TRACE;

pub const ERROR_LOG_FILENAME: &str = "error.log";
pub const INFO_LOG_FILENAME: &str = "info.log";
#[cfg(debug_assertions)]
pub const DEBUG_LOG_FILENAME: &str = "debug.log";

/// ログディレクトリのパスを取得します。
const MAX_LOG_FILES: usize = 5;

#[cfg(debug_assertions)]
const ROTATION_CYCLE: rolling::Rotation = rolling::Rotation::NEVER;
#[cfg(not(debug_assertions))]
const ROTATION_CYCLE: rolling::Rotation = rolling::Rotation::WEEKLY;

fn appender(
    rotation: rolling::Rotation,
    directory: impl AsRef<Path>,
    filename_prefix: impl Into<String>,
) -> Result<rolling::RollingFileAppender, InitError> {
    Ok(rolling::Builder::new()
        .rotation(rotation)
        .filename_prefix(filename_prefix)
        .max_log_files(MAX_LOG_FILES)
        .build(directory)?)
}

static RELOAD_LOG_FILTER_HANDLE: OnceLock<Handle<EnvFilter, Registry>> = OnceLock::new();

pub fn log_filter_handle() -> &'static Handle<EnvFilter, Registry> {
    RELOAD_LOG_FILTER_HANDLE.get().unwrap()
}

#[cfg(debug_assertions)]
pub const DEFAULT_LOG_LEVEL: &str = "debug";
#[cfg(not(debug_assertions))]
pub const DEFAULT_LOG_LEVEL: &str = "info";

struct LoggerInitializer;
register_pre_init!(LoggerInitializer);
impl PreInitializer for LoggerInitializer {
    const INITIALIZER_ID: &'static str = "logger";
    const DEPENDENCIES: &'static [&'static str] = &[];
    const PRIORITY: Option<usize> = Some(usize::MAX);

    fn init() -> anyhow::Result<()> {
        let log_dir = log_dir();
        let stdout_logger = std::io::stdout.with_max_level(STDOUT_LOG_LEVEL);
        let stderr_logger = std::io::stderr.with_max_level(STDERR_LOG_LEVEL);
        let error_appender = appender(ROTATION_CYCLE, &log_dir, ERROR_LOG_FILENAME)?
            .with_max_level(ERROR_LOG_FILE_LEVEL);
        let info_appender = appender(ROTATION_CYCLE, &log_dir, INFO_LOG_FILENAME)?
            .with_max_level(INFO_LOG_FILE_LEVEL);

        let info_debug_appender = info_appender;
        #[cfg(debug_assertions)]
        let info_debug_appender = info_debug_appender.or_else(
            rolling::never(&log_dir, DEBUG_LOG_FILENAME).with_max_level(DEBUG_LOG_FILE_LEVEL),
        );

        let writer = stderr_logger
            .or_else(stdout_logger)
            .and(error_appender.or_else(info_debug_appender));

        let (filter, handle) = tracing_subscriber::reload::Layer::<EnvFilter, _>::new(
            EnvFilter::new(DEFAULT_LOG_LEVEL),
        );
        RELOAD_LOG_FILTER_HANDLE.set(handle).unwrap();
        tracing_subscriber::registry()
            .with(filter)
            .with(
                tracing_subscriber::fmt::Layer::new()
                    .with_ansi(false)
                    .with_file(cfg!(debug_assertions))
                    .with_line_number(cfg!(debug_assertions))
                    .with_writer(writer),
            )
            .init();
        Ok(())
    }
}
