use std::io::Write as _;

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

const FORMATTED_V2_CODE: &str = r##"world {
    child "3" option=#true
    child "4" /-another_option=#nan

}
"##;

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

fn check_command(path: Option<&std::path::Path>) -> assert_cmd::Command {
    let mut cmd = kdlfmt_command(path);

    cmd.arg("check");

    cmd
}

#[test]
fn help_arg_outputs_message() {
    check_command(None)
        .arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::is_empty().not());
}

#[cfg(test)]
mod auto {
    use rstest::rstest;

    use crate::{
        BROKEN_V1_CODE, BROKEN_V2_CODE, FORMATTED_V1_CODE, FORMATTED_V2_CODE, INVALID_V1_CODE,
        INVALID_V2_CODE, check_command, setup_test_input,
    };

    #[rstest]
    #[case::v1(FORMATTED_V1_CODE)]
    #[case::v2(FORMATTED_V2_CODE)]
    fn success_with_formatted_input(#[case] formatted: &str) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let file = setup_test_input(dir.path(), formatted)?;

        check_command(Some(dir.path()))
            .arg(file.path())
            .assert()
            .success();

        Ok(())
    }

    #[rstest]
    #[case::v1(FORMATTED_V1_CODE)]
    #[case::v2(FORMATTED_V2_CODE)]
    fn success_with_formatted_input_stdin(#[case] formatted: &str) {
        check_command(None)
            .arg("--stdin")
            .write_stdin(formatted)
            .assert()
            .success();
    }

    #[rstest]
    #[case::v1(BROKEN_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE)]
    fn fail_with_unformatted_input(#[case] broken: &str) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let file = setup_test_input(dir.path(), broken)?;

        check_command(Some(dir.path()))
            .arg(file.path())
            .assert()
            .failure();

        let content_after = std::fs::read_to_string(file.path())?;
        assert_eq!(content_after, broken);

        Ok(())
    }

    #[rstest]
    #[case::v1(BROKEN_V1_CODE)]
    #[case::v2(BROKEN_V2_CODE)]
    fn fail_with_unformatted_input_stdin(#[case] broken: &str) {
        check_command(None)
            .arg("--stdin")
            .write_stdin(broken)
            .assert()
            .failure();
    }

    #[test]
    fn do_nothing_without_input() {
        check_command(None).assert().success();
    }

    #[rstest]
    #[case::v1(FORMATTED_V1_CODE)]
    #[case::v2(FORMATTED_V2_CODE)]
    fn accepts_multiple_paths(#[case] formatted: &str) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file1 = setup_test_input(dir.path(), formatted)?;
        let file2 = setup_test_input(dir.path(), formatted)?;

        check_command(Some(dir.path()))
            .arg(file1.path())
            .arg(file2.path())
            .assert()
            .success();
        Ok(())
    }

    #[rstest]
    #[case::v1(INVALID_V1_CODE)]
    #[case::v2(INVALID_V2_CODE)]
    fn it_should_fail_if_kdl_is_invalid(#[case] invalid: &str) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let file = setup_test_input(dir.path(), invalid)?;

        check_command(Some(dir.path()))
            .arg(file.path())
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing file "));

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, invalid);

        Ok(())
    }

    #[test]
    fn it_should_fail_if_kdl_is_invalid_stdin() {
        check_command(None)
            .arg("--stdin")
            .write_stdin(INVALID_V1_CODE)
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing content"));

        check_command(None)
            .arg("--stdin")
            .write_stdin(INVALID_V2_CODE)
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing content"));
    }
}

#[cfg(test)]
mod explicit_version {
    use rstest::rstest;

    use crate::{
        BROKEN_V1_CODE, BROKEN_V2_CODE, FORMATTED_V1_CODE, FORMATTED_V2_CODE, INVALID_V1_CODE,
        INVALID_V2_CODE, check_command, setup_test_input,
    };

    #[rstest]
    #[case::v1("v1", FORMATTED_V1_CODE)]
    #[case::v2("v2", FORMATTED_V2_CODE)]
    fn success_with_formatted_input(
        #[case] kdl_version: &str,
        #[case] formatted: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), formatted)?;

        check_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg(kdl_version)
            .arg(file.path())
            .assert()
            .success();

        Ok(())
    }

    #[rstest]
    #[case::v1("v1", FORMATTED_V1_CODE)]
    #[case::v2("v2", FORMATTED_V2_CODE)]
    fn success_with_formatted_input_stdin(#[case] kdl_version: &str, #[case] formatted: &str) {
        check_command(None)
            .arg("--kdl-version")
            .arg(kdl_version)
            .arg("--stdin")
            .write_stdin(formatted)
            .assert()
            .success();
    }

    #[rstest]
    #[case::v1("v1", BROKEN_V1_CODE)]
    #[case::v2("v2", BROKEN_V2_CODE)]
    fn fail_with_unformatted_input(
        #[case] kdl_version: &str,
        #[case] broken: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), broken)?;

        check_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg(kdl_version)
            .arg(file.path())
            .assert()
            .failure();

        let content_after = std::fs::read_to_string(file.path())?;
        assert_eq!(content_after, broken);

        Ok(())
    }

    #[rstest]
    #[case::v1("v1", BROKEN_V1_CODE)]
    #[case::v2("v2", BROKEN_V2_CODE)]
    fn fail_with_unformatted_input_stdin(#[case] kdl_version: &str, #[case] broken: &str) {
        check_command(None)
            .arg("--kdl-version")
            .arg(kdl_version)
            .arg("--stdin")
            .write_stdin(broken)
            .assert()
            .failure();
    }

    #[rstest]
    #[case::v1("v1")]
    #[case::v2("v2")]
    fn do_nothing_without_input(#[case] kdl_version: &str) {
        check_command(None)
            .arg("--kdl-version")
            .arg(kdl_version)
            .assert()
            .success();
    }

    #[rstest]
    #[case::v1("v1", FORMATTED_V1_CODE)]
    #[case::v2("v2", FORMATTED_V2_CODE)]
    fn accepts_multiple_paths(
        #[case] kdl_version: &str,
        #[case] formatted: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file1 = setup_test_input(dir.path(), formatted)?;
        let file2 = setup_test_input(dir.path(), formatted)?;

        check_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg(kdl_version)
            .arg(file1.path())
            .arg(file2.path())
            .assert()
            .success();

        Ok(())
    }

    #[rstest]
    #[case::v1("v1", INVALID_V1_CODE)]
    #[case::v2("v2", INVALID_V2_CODE)]
    fn it_should_fail_if_kdl_is_invalid(
        #[case] kdl_version: &str,
        #[case] invalid: &str,
    ) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;

        let file = setup_test_input(dir.path(), invalid)?;

        check_command(Some(dir.path()))
            .arg("--kdl-version")
            .arg(kdl_version)
            .arg(file.path())
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing file "));

        let output = std::fs::read_to_string(file.path())?;

        assert_eq!(output, invalid);

        Ok(())
    }

    #[rstest]
    #[case::v1("v1", INVALID_V1_CODE)]
    #[case::v2("v2", INVALID_V2_CODE)]
    fn it_should_fail_if_kdl_is_invalid_stdin(#[case] kdl_version: &str, #[case] invalid: &str) {
        check_command(None)
            .arg("--kdl-version")
            .arg(kdl_version)
            .arg("--stdin")
            .write_stdin(invalid)
            .assert()
            .failure()
            .stderr(predicates::str::contains("Error parsing content"));
    }
}
