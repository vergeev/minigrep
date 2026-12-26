use std::process::Command;

#[test]
fn reports_missing_arguments() {
    let executable = env!("CARGO_BIN_EXE_minigrep");

    let output = Command::new(executable)
        .output()
        .expect("failed to execute the binary");

    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "need both query and path params\n"
    );
}

#[test]
fn reports_missing_path_argument() {
    let executable = env!("CARGO_BIN_EXE_minigrep");

    let output = Command::new(executable)
        .args(["some_query"])
        .output()
        .expect("failed to execute the binary");

    assert!(!output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stderr), "no path param\n");
}
