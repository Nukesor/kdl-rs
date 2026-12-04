use std::{fs, path::PathBuf, time::Instant};

use crate::{
    cli::{FormatCommandArguments, read_stdin},
    config::KdlFmtConfig,
    error::KdlFmtError,
    fs::{is_kdl_file, setup_walker},
    kdl::{format_kdl, parse_kdl},
    terminal::{print_format_changed_file, print_format_finished, print_format_unchanged_file},
};

/// Run the formatting subcommand with the file to format being passed in via stdin.
///
// TODO: Add an option that allows writing the formatted output to specific location.
fn run_from_stdin(args: &FormatCommandArguments, config: &KdlFmtConfig) -> Result<(), KdlFmtError> {
    // Read the file and parse it
    let input = read_stdin().map_err(|source| KdlFmtError::ReadStdin { source })?;
    let (parsed, version) = parse_kdl(&input, args.kdl_version)
        .map_err(|report| KdlFmtError::ParseKdl { path: None, report })?;

    // Determine the formatting config that applies to the current directory.
    let actual_config =
        KdlFmtConfig::get_editorconfig_or_default(config, &PathBuf::from("dummy.kdl"));
    let format_config = actual_config.get_formatter_config();

    let formatted = format_kdl(parsed, &format_config, version);

    print!("{formatted}");

    Ok(())
}

/// Run the formatting subcommand with the paths to the files to format being provided as arguments.
///
/// Each path is individually checked, while directories are walked through recursively.
fn run_from_args(args: &FormatCommandArguments, config: &KdlFmtConfig) -> Result<(), KdlFmtError> {
    let mut paths = Vec::new();

    for path in &args.input {
        paths.push(PathBuf::from(path));
    }

    // TODO: If no parameters are given, we should pick the CWD as default directory.
    if paths.is_empty() {
        return Ok(());
    }

    let walker = setup_walker(paths);
    let overall_start_time = Instant::now();
    let mut file_count = 0;

    for entry in walker {
        let file_start_time = Instant::now();
        let file_path = entry.path();

        if is_kdl_file(&entry) {
            let input = fs::read_to_string(file_path).map_err(|source| KdlFmtError::IoPath {
                path: file_path.into(),
                context: "reading file".into(),
                source,
            })?;

            let (parsed, version) =
                parse_kdl(&input, args.kdl_version).map_err(|report| KdlFmtError::ParseKdl {
                    path: Some(file_path.to_path_buf()),
                    report,
                })?;

            // Determine the formatting config that applies to the location of the given file.
            // Each file might have its own kdlfmt config or its own editorconfig override, which is
            // why we need to check this for every file.
            let actual_config =
                KdlFmtConfig::get_editorconfig_or_default(config, &PathBuf::from(entry.path()));
            let format_config = actual_config.get_formatter_config();

            // Run the actual formatter logic
            let formatted = format_kdl(parsed, &format_config, version);

            // Stop time tracking
            let time_elapsed = file_start_time.elapsed();

            // Print statistics on how long the formatting took.
            if formatted == input {
                print_format_unchanged_file(file_path, time_elapsed);
            } else {
                fs::write(file_path, &formatted).map_err(|source| KdlFmtError::IoPath {
                    path: file_path.into(),
                    context: "writing formatted file".into(),
                    source,
                })?;
                print_format_changed_file(file_path, time_elapsed);
            }

            file_count += 1;
        }
    }

    print_format_finished(file_count, overall_start_time.elapsed());

    Ok(())
}

/// Helper wrapper that decides whether we should read from stdin or check specific files
pub fn run(args: &FormatCommandArguments, config: &KdlFmtConfig) -> Result<(), KdlFmtError> {
    if args.stdin || (args.input.len() == 1 && args.input.first().is_some_and(|v| v == "-")) {
        run_from_stdin(args, config)
    } else {
        run_from_args(args, config)
    }
}
