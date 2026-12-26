use core::str;
use std::process::Command;

#[test]
fn reports_missing_arguments() {
    let executable = env!("CARGO_BIN_EXE_minigrep");
    let mut command = Command::new(executable);

    let status = command.status().expect("process failed to execute");
    let output = command.output().expect("failed to capture output");
    let stderr = str::from_utf8(&output.stderr).expect("could not parse stderr as utf-8");

    assert!(!status.success());
    assert!(stderr == "need both query and path params\n");
}
