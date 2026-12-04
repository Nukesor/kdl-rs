use std::path::PathBuf;

#[derive(Debug)]
pub enum KdlFmtError {
    Io {
        source: std::io::Error,
    },
    IoPath {
        path: PathBuf,
        context: String,
        source: std::io::Error,
    },
    ParseKdl {
        path: Option<std::path::PathBuf>,
        source: miette::Error,
    },
    ReadStdin {
        source: std::io::Error,
    },
    CheckModeChanges,
    ConfigAlreadyExist,
}

impl std::fmt::Display for KdlFmtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { source } => source.fmt(f),
            Self::IoPath {
                path,
                source,
                context,
            } => write!(f, "I/O Error while {context} at {path:?}:\n{source}"),
            Self::ReadStdin { source } => write!(f, "Error reading input from stdin - {source}"),
            Self::ParseKdl { path, source } => {
                if let Some(path) = path {
                    write!(f, "Error parsing file '{}' - {source:?}", path.display())
                } else {
                    write!(f, "Error parsing content - {source:?}")
                }
            }
            Self::CheckModeChanges => write!(f, "Found changes while running in check mode"),
            Self::ConfigAlreadyExist => write!(f, "A config already exists in this directory"),
        }
    }
}

impl std::error::Error for KdlFmtError {}
