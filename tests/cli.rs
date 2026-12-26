mod common;

#[test]
fn reports_missing_arguments() {
    let output = common::run_minigrep(std::iter::empty::<&str>());

    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "need both query and path params\n"
    );
}

#[test]
fn reports_missing_path_argument() {
    let output = common::run_minigrep(["searchstring"]);

    assert!(!output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stderr), "no path param\n");
}

#[test]
fn reports_no_such_file() {
    let output = common::run_minigrep(["searchstring", "tests/fixtures/missing.txt"]);

    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}

#[test]
fn finds_string_on_the_first_line() {
    let output = common::run_minigrep(["searchstring", "tests/fixtures/example-filename.txt"]);

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "0:searchstring\n");
}
