//! Helpers that are shared between integration tests.

use std::io::Write as _;

pub const BROKEN_V1_CODE: &str = r#"world          {
      child  "1"
 child                "2"
   }
"#;

pub const FORMATTED_V1_CODE: &str = r#"world {
    child "1"
    child "2"
}
"#;

pub const BROKEN_V2_CODE: &str = r##"world          {
      child  "3"   option=#true
 child "4"      /-another_option=#nan
}
"##;

pub const FORMATTED_V2_CODE: &str = r#"world {
    child "3" option=#true
    child "4" /-another_option=#nan

}
"#;

pub const INVALID_V1_CODE: &str = r#""""""""#;

pub const INVALID_V2_CODE: &str = r#""""""""#;

/// Build a command for the kdlfmt binary, optionally setting the CWD to `path`.
pub fn kdlfmt_command(path: Option<&std::path::Path>) -> assert_cmd::Command {
    let mut cmd = assert_cmd::cargo_bin_cmd!("kdlfmt");

    if let Some(path) = path {
        cmd.current_dir(path);
    }

    cmd
}

/// Write the given input to a new temporary `.kdl` file inside of a given directory.
pub fn setup_test_input(
    dir: &std::path::Path,
    code: &str,
) -> std::io::Result<tempfile::NamedTempFile> {
    let mut b = tempfile::Builder::new();

    b.rand_bytes(12).suffix(".kdl");

    let mut f = b.tempfile_in(dir)?;

    f.write_all(code.as_bytes())?;
    f.flush()?;

    Ok(f)
}
