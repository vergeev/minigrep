use std::env;
use std::env::Args;
use std::fs::File;
use std::io::Read;

fn parse_args(raw_args: Args) -> (String, String) {
    let parsed_args: Vec<String> = raw_args.collect();

    let query = parsed_args[1].clone();
    let path = parsed_args[2].clone();

    (query, path)
}

fn read_file(path: &String, contents: &mut String) {
    let mut file = File::open(path).unwrap();
    file.read_to_string(contents).unwrap();
}

fn main() {
    let (query, path) = parse_args(env::args());

    let mut contents = String::new();
    read_file(&path, &mut contents);

    let lines: Vec<&str> = contents.split("\n").collect();
    for (i, line) in lines.iter().enumerate() {
        if line.contains(query.as_str()) {
            println!("{}:{}", i + 1, line);
        }
    }
}
