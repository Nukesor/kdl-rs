use std::io::Write;

use predicates::prelude::PredicateBooleanExt;

const BROKEN_V1_CODE: &str = r#"world          {
      child  "1"
 child                "2"
   }
"#;

const FORMATTED_V1_CODE: &str = r#"world {
    child "1"
    child "2"
}
"#;

const BROKEN_V2_CODE: &str = r##"world          {
      child  "3"   option=#true
 child "4"      /-another_option=#nan
}
"##;

const FORMATTED_V2_CODE: &str = r#"world {
    child "3" option=#true
    child "4" /-another_option=#nan

}
"#;

const INVALID_V1_CODE: &str = r#""""""""#;

const INVALID_V2_CODE: &str = r#""""""""#;

fn kdlfmt_command(path: Option<&std::path::Path>) -> assert_cmd::Command {
    let mut cmd = assert_cmd::cargo_bin_cmd!("kdlfmt");

    if let Some(path) = path {
        cmd.current_dir(path);
    }

    cmd
}

fn setup_test_input(dir: &std::path::Path, code: &str) -> std::io::Result<tempfile::NamedTempFile> {
    let mut b = tempfile::Builder::new();

    b.rand_bytes(12).suffix(".kdl");

    let mut f = b.tempfile_in(dir)?;

    f.write_all(code.as_bytes())?;
    f.flush()?;

    Ok(f)
}

fn init_command(path: Option<&std::path::Path>) -> assert_cmd::Command {
    let mut cmd = kdlfmt_command(path);

    cmd.arg("init");

    cmd
}

fn format_command(path: Option<&std::path::Path>) -> assert_cmd::Command {
    let mut cmd = kdlfmt_command(path);

    cmd.arg("format");

    cmd
}

#[test]
fn help_arg_outputs_message() {
    format_command(None)
        .arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::is_empty().not());
}

#[cfg(test)]
mod auto {
    use predicates::prelude::PredicateBooleanExt;
    use rstest::rstest;

    use crate::{
        BROKEN_V1_CODE, BROKEN_V2_CODE, FORMATTED_V1_CODE, FORMATTED_V2_CODE, INVALID_V1_CODE,
        INVALID_V2_CODE, format_command, init_command, setup_test_input,
    };

    #[rstest]
    #[case::v1(BROKEN_V1_CODE, FORMATTED_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE, FORMATTED_V2_CODE)]
    fn formats_broken_code(#[case] broken: &str, #[case] formatted: &str) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), broken)?;

        format_command(Some(dir.path()))
            .arg(file.path())
            .assert()
            .success()
            .stderr(predicates::str::contains("(unchanged)").not());

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, formatted);

        Ok(())
    }

    #[rstest]
    #[case::v1(BROKEN_V1_CODE, FORMATTED_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE, FORMATTED_V2_CODE)]
    fn formats_broken_code_with_config(
        #[case] broken: &str,
        #[case] formatted: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        init_command(Some(dir.path())).assert().success();

        let file = setup_test_input(dir.path(), broken)?;

        format_command(Some(dir.path()))
            .arg(file.path())
            .assert()
            .success()
            .stderr(predicates::str::contains("(unchanged)").not());

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, formatted);

        Ok(())
    }

    #[rstest]
    #[case::v1(BROKEN_V1_CODE, FORMATTED_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE, FORMATTED_V2_CODE)]
    fn formats_broken_code_with_config_path(
        #[case] broken: &str,
        #[case] formatted: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        init_command(Some(dir.path())).assert().success();

        let config_path = dir.path().join("new-config.kdl");

        std::fs::copy(dir.path().join("kdlfmt.kdl"), &config_path)?;

        let _ = std::fs::remove_file(dir.path().join("kdlfmt.kdl"));

        let file = setup_test_input(dir.path(), broken)?;

        format_command(Some(dir.path()))
            .arg("--config")
            .arg(&config_path)
            .arg(file.path())
            .assert()
            .success()
            .stderr(predicates::str::contains("(unchanged)").not());

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, formatted);

        Ok(())
    }

    #[rstest]
    #[case::v1(FORMATTED_V1_CODE)]
    #[case::v2(FORMATTED_V2_CODE)]
    fn prints_if_file_wasnt_changed(#[case] formatted: &str) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), formatted)?;

        format_command(Some(dir.path()))
            .arg(file.path())
            .assert()
            .success()
            .stderr(predicates::str::contains("(unchanged)"));

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, formatted);

        Ok(())
    }

    #[rstest]
    #[case::v1(BROKEN_V1_CODE, FORMATTED_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE, FORMATTED_V2_CODE)]
    fn accepts_multiple_paths(
        #[case] broken: &str,
        #[case] formatted: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file1 = setup_test_input(dir.path(), broken)?;
        let file2 = setup_test_input(dir.path(), broken)?;

        format_command(Some(dir.path()))
            .arg(file1.path())
            .arg(file2.path())
            .assert()
            .success();

        {
            let output = std::fs::read_to_string(file1.path())?;

            assert_eq!(output, formatted);
        };

        {
            let output = std::fs::read_to_string(file2.path())?;

            assert_eq!(output, formatted);
        };

        Ok(())
    }

    #[rstest]
    #[case::v1(BROKEN_V1_CODE, FORMATTED_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE, FORMATTED_V2_CODE)]
    fn formats_broken_code_stdin(#[case] broken: &str, #[case] formatted: &str) {
        format_command(None)
            .arg("--stdin")
            .write_stdin(broken)
            .assert()
            .success()
            .stdout(predicates::str::contains(formatted));
    }

    #[test]
    fn do_nothing_without_input() {
        format_command(None).assert().success();
    }

    #[rstest]
    #[case::v1(INVALID_V1_CODE)]
    #[case::v2(INVALID_V2_CODE)]
    fn it_should_fail_if_kdl_is_invalid(#[case] invalid: &str) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), invalid)?;

        format_command(Some(dir.path()))
            .arg(file.path())
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing file "));

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, invalid);

        Ok(())
    }

    #[rstest]
    #[case::v1(INVALID_V1_CODE)]
    #[case::v2(INVALID_V2_CODE)]
    fn it_should_fail_if_kdl_is_invalid_stdin(#[case] invalid: &str) {
        format_command(None)
            .arg("--stdin")
            .write_stdin(invalid)
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing content"));
    }

    /// Make sure that files without kdl extension are also formatted if they're explicitly specified.
    #[rstest]
    #[case::v1(BROKEN_V1_CODE, FORMATTED_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE, FORMATTED_V2_CODE)]
    fn formats_explicit_file_without_kdl_extension(
        #[case] broken: &str,
        #[case] formatted: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let explicit = dir.path().join("file_with_no_kdl_extension");
        std::fs::write(&explicit, broken)?;

        format_command(Some(dir.path()))
            .arg(&explicit)
            .assert()
            .success();

        assert_eq!(std::fs::read_to_string(&explicit)?, formatted);

        Ok(())
    }
}

#[cfg(test)]
mod v1 {
    use predicates::prelude::PredicateBooleanExt;

    use crate::{
        BROKEN_V1_CODE, FORMATTED_V1_CODE, INVALID_V1_CODE, format_command, setup_test_input,
    };

    #[test]
    fn formats_broken_code() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), BROKEN_V1_CODE)?;

        format_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg("v1")
            .arg(file.path())
            .assert()
            .success()
            .stderr(predicates::str::contains("(unchanged)").not());

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, FORMATTED_V1_CODE);

        Ok(())
    }

    #[test]
    fn formats_broken_code_stdin() {
        format_command(None)
            .arg("--kdl-version")
            .arg("v1")
            .arg("--stdin")
            .write_stdin(BROKEN_V1_CODE)
            .assert()
            .success()
            .stdout(predicates::str::contains(FORMATTED_V1_CODE));
    }

    #[test]
    fn do_nothing_without_input() {
        format_command(None)
            .arg("--kdl-version")
            .arg("v1")
            .assert()
            .success();
    }

    #[test]
    fn accepts_multiple_paths() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file1 = setup_test_input(dir.path(), BROKEN_V1_CODE)?;
        let file2 = setup_test_input(dir.path(), BROKEN_V1_CODE)?;

        format_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg("v1")
            .arg(file1.path())
            .arg(file2.path())
            .assert()
            .success();

        {
            let output = std::fs::read_to_string(file1.path())?;

            assert_eq!(output, FORMATTED_V1_CODE);
        };

        {
            let output = std::fs::read_to_string(file2.path())?;

            assert_eq!(output, FORMATTED_V1_CODE);
        };

        Ok(())
    }

    #[test]
    fn it_should_fail_if_kdl_is_invalid() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), INVALID_V1_CODE)?;

        format_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg("v1")
            .arg(file.path())
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing file "));

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, INVALID_V1_CODE);

        Ok(())
    }

    #[test]
    fn it_should_fail_if_kdl_is_invalid_stdin() {
        format_command(None)
            .arg("--kdl-version")
            .arg("v1")
            .arg("--stdin")
            .write_stdin(INVALID_V1_CODE)
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing content"));
    }
}

#[cfg(test)]
mod v2 {
    use predicates::prelude::PredicateBooleanExt;

    use crate::{
        BROKEN_V2_CODE, FORMATTED_V2_CODE, INVALID_V2_CODE, format_command, setup_test_input,
    };

    #[test]
    fn formats_broken_code() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), BROKEN_V2_CODE)?;

        format_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg("v2")
            .arg(file.path())
            .assert()
            .success()
            .stderr(predicates::str::contains("(unchanged)").not());

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, FORMATTED_V2_CODE);

        Ok(())
    }

    #[test]
    fn formats_broken_code_stdin() {
        format_command(None)
            .arg("--kdl-version")
            .arg("v2")
            .arg("--stdin")
            .write_stdin(BROKEN_V2_CODE)
            .assert()
            .success()
            .stdout(predicates::str::contains(FORMATTED_V2_CODE));
    }

    #[test]
    fn do_nothing_without_input() {
        format_command(None)
            .arg("--kdl-version")
            .arg("v2")
            .assert()
            .success();
    }

    #[test]
    fn accepts_multiple_paths() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file1 = setup_test_input(dir.path(), BROKEN_V2_CODE)?;
        let file2 = setup_test_input(dir.path(), BROKEN_V2_CODE)?;

        format_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg("v2")
            .arg(file1.path())
            .arg(file2.path())
            .assert()
            .success();

        {
            let output = std::fs::read_to_string(file1.path())?;

            assert_eq!(output, FORMATTED_V2_CODE);
        };

        {
            let output = std::fs::read_to_string(file2.path())?;

            assert_eq!(output, FORMATTED_V2_CODE);
        };

        Ok(())
    }

    #[test]
    fn it_should_fail_if_kdl_is_invalid() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), INVALID_V2_CODE)?;

        format_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg("v2")
            .arg(file.path())
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing file "));

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, INVALID_V2_CODE);

        Ok(())
    }

    #[test]
    fn it_should_fail_if_kdl_is_invalid_stdin() {
        format_command(None)
            .arg("--kdl-version")
            .arg("v2")
            .arg("--stdin")
            .write_stdin(INVALID_V2_CODE)
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing content"));
    }
}
