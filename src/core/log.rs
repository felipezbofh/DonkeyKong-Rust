#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Fatal,
    Error,
    Warning,
    Info,
}

pub const FMT_FATAL: &str = "\x1b[1;31m";
pub const FMT_ERROR: &str = "\x1b[1;31m";
pub const FMT_WARNING: &str = "\x1b[1;33m";
pub const FMT_INFO: &str = "\x1b[1;36m";
pub const FMT_BOLD: &str = "\x1b[1m";
pub const FMT_CLEAR: &str = "\x1b[0m";

pub fn log(lvl: LogLevel, msg: &str) {
    let prefix = match lvl {
        LogLevel::Fatal => format!("{FMT_FATAL}fatal: {FMT_CLEAR}"),
        LogLevel::Error => format!("{FMT_ERROR}error: {FMT_CLEAR}"),
        LogLevel::Warning => format!("{FMT_WARNING}warning: {FMT_CLEAR}"),
        LogLevel::Info => format!("{FMT_INFO}info: {FMT_CLEAR}"),
    };
    println!("{prefix}{msg}");
}
