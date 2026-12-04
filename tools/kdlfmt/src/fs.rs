use std::{iter::Flatten, path::PathBuf};

const KDLFMT_IGNORE_FILE_NAME: &str = ".kdlfmtignore";

pub const KDL_FILE_EXTENSION: &str = "kdl";

/// Sets up the walker, traverses through all given paths.
///
/// Directories are traversed recursively.
// TODO: We should probably add a parameter to disable recursive traversal.
pub fn setup_walker(mut paths: Vec<PathBuf>) -> Flatten<ignore::Walk> {
    let path = paths.pop().unwrap_or_else(|| PathBuf::from("."));

    let mut walker = ignore::WalkBuilder::new(path);

    for path in paths {
        walker.add(path);
    }

    walker
        .standard_filters(true)
        .parents(true)
        .hidden(true)
        .add_custom_ignore_filename(KDLFMT_IGNORE_FILE_NAME)
        .build()
        .flatten()
}

/// Returns whether a walked entry is a kdl file that should be processed.
pub fn is_kdl_file(entry: &ignore::DirEntry) -> bool {
    let path = entry.path();

    // Only parse files
    if !path.is_file() {
        return false;
    }

    // In case of `depth == 0`, this file was explicitly specified and should always be linted.
    entry.depth() == 0 ||
    // For all cases where a directory is walked (i.e. `depth >= 1`), only `.kdl` files should be
    // checked.
        path.extension().is_some_and(|ft| ft == KDL_FILE_EXTENSION)
}
