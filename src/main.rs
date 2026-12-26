use std::env;
use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1); // skip the name of the binary
    // ignore any remaning arguments for now
    match (args.next(), args.next()) {
        (Some(query), Some(path)) => match fs::read_to_string(path) {
            Result::Ok(contents) => {
                contents
                    .split("\n")
                    .enumerate()
                    .filter(|(_, s)| s.contains(&query))
                    .for_each(|(i, s)| println!("{}:{}", i + 1, s));
                ExitCode::SUCCESS
            }
            Result::Err(err) => {
                eprintln!("{}", err);
                ExitCode::FAILURE
            }
        },
        (Some(_), None) => {
            eprintln!("no path param");
            ExitCode::FAILURE
        }
        (None, _) => {
            eprintln!("need both query and path params");
            ExitCode::FAILURE
        }
    }
}
