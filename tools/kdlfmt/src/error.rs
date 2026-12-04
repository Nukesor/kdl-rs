use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum KdlFmtError {
    #[error(transparent)]
    Io { source: std::io::Error },
    #[error("I/O Error while {context} at {path:?}:\n{source}")]
    IoPath {
        path: PathBuf,
        context: String,
        source: std::io::Error,
    },
    #[error(
        "Error parsing {} - {report:?}",
        .path.as_ref().map_or_else(
            || "content".to_owned(),
            |path| format!("file '{}'", path.display()),
        )
    )]
    ParseKdl {
        path: Option<std::path::PathBuf>,
        report: miette::Error,
    },
    #[error("Error reading input from stdin - {source}")]
    ReadStdin { source: std::io::Error },
    #[error("Found changes while running in check mode")]
    CheckModeChanges,
    #[error("A config already exists in this directory")]
    ConfigAlreadyExist,
}
