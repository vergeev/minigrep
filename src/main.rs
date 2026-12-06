use std::env;
use std::env::Args;
use std::fs;
use std::process::ExitCode;

fn parse_args(args: &mut Args) -> (Option<String>, Option<String>) {
    let mut args = args.skip(1); // skip the name of the binary
    (args.next(), args.next())
}

fn main() -> ExitCode {
    match parse_args(&mut env::args()) {
        (None, None) => {
            eprintln!("no query and path params");
            ExitCode::FAILURE
        }
        (_, None) => {
            eprintln!("no path param");
            ExitCode::FAILURE
        }
        (None, _) => {
            eprintln!("path param received, somehow no query param");
            ExitCode::FAILURE
        }
        (Some(query), Some(path)) => match fs::read_to_string(path) {
            Result::Err(err) => {
                eprintln!("{}", err);
                ExitCode::FAILURE
            }
            Result::Ok(contents) => {
                contents
                    .split("\n")
                    .enumerate()
                    .filter(|(_, s)| s.contains(&query))
                    .for_each(|(i, s)| println!("{}:{}", i, s));
                ExitCode::SUCCESS
            }
        },
    }
}
