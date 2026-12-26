use crate::common::run_minigrep;

mod common;

#[test]
fn reports_missing_arguments() {
    let args: Vec<String> = Vec::new();

    let output = run_minigrep(args);

    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "need both query and path params\n"
    );
}

#[test]
fn reports_missing_path_argument() {
    let output = run_minigrep(["some_query"]);

    assert!(!output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stderr), "no path param\n");
}
