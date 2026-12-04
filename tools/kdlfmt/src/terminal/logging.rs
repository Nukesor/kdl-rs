use std::io::Write;

use console::style;
use env_logger::Builder;
use log::{Level, LevelFilter};

use crate::cli::LogLevel;

impl From<LogLevel> for LevelFilter {
    fn from(value: LogLevel) -> Self {
        match value {
            LogLevel::Off => Self::Off,
            LogLevel::Error => Self::Error,
            LogLevel::Warn => Self::Warn,
            LogLevel::Info => Self::Info,
            LogLevel::Debug => Self::Debug,
            LogLevel::Trace => Self::Trace,
        }
    }
}

pub fn setup_logger(log_level: LogLevel) {
    Builder::from_env("KDLFMT_LOG")
        .filter(None, LevelFilter::Off)
        .filter_module("kdlfmt::terminal", log_level.into())
        .format_timestamp(None)
        .format_module_path(false)
        .format_target(false)
        .format_level(false)
        .format(move |buf, record| match record.level() {
            Level::Error => {
                writeln!(buf, "{}", style(format!("{}", record.args())).red().bold())
            }
            Level::Warn => writeln!(
                buf,
                "{}",
                style(format!("{}", record.args())).yellow().bold()
            ),
            Level::Info => writeln!(buf, "{}", record.args()),
            Level::Debug | Level::Trace => {
                writeln!(buf, "{}", style(format!("{}", record.args())).dim())
            }
        })
        .init();
}
