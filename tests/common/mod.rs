use std::ffi::OsStr;
use std::process::{Command, Output};

pub fn run_minigrep<I, S>(args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let executable = env!("CARGO_BIN_EXE_minigrep");

    Command::new(executable)
        .args(args)
        .output()
        .expect("failed to execute the binary")
}
