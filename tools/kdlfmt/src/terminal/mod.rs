use core::time::Duration;
use std::path::Path;

use console::style;
use log::{error, info, warn};

use crate::error::KdlFmtError;

pub mod logging;

/// Prints an error that aborted the current command.
///
/// The logger only emits messages from this module, which is why errors must be logged here.
pub fn print_error(error: &KdlFmtError) {
    error!("{error}");
}

/// Prints the formatting stats for a file that changed during formatting.
pub fn print_format_changed_file(path: &Path, duration: Duration) {
    info!("{} finished in {}ms", path.display(), duration.as_millis());
}

/// Prints the formatting stats for a file that didn't change during formatting.
pub fn print_format_unchanged_file(path: &Path, duration: Duration) {
    info!(
        "{}",
        style(format!(
            "{} finished in {}ms (unchanged)",
            path.display(),
            duration.as_millis()
        ))
        .dim()
    );
}

/// Prints the final summary of a formatting process.
pub fn print_format_finished(file_count: usize, duration: Duration) {
    let millis = duration.as_millis();

    let time_taken = if millis > 1000 {
        format!("{}s", duration.as_secs())
    } else {
        format!("{millis}ms")
    };

    let file_or_files = if file_count == 1 { "file" } else { "files" };

    info!("{file_count} {file_or_files} was formatted in {time_taken}");
}

pub fn print_check_changed_file(path: &Path) {
    warn!(
        "{}",
        style(format!("{} is not formatted", path.display()))
            .bold()
            .red()
    );
}
