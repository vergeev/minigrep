use std::env;
use std::fs::File;
use std::io::Read;

fn parse_args(query: &mut String, path: &mut String) {
    let parsed_args: Vec<String> = env::args().collect();
    *query = parsed_args[1].clone();
    *path = parsed_args[2].clone();
}

fn read_file(path: &String, contents: &mut String) {
    let mut file = File::open(path).unwrap();
    file.read_to_string(contents).unwrap();
}

fn scan_contents<'a>(query: &String, contents: &'a String, result: &mut Vec<(usize, &'a str)>) {
    let lines: Vec<&str> = contents.split("\n").collect();
    for (i, line) in lines.iter().enumerate() {
        if line.contains(query.as_str()) {
            result.push((i, line));
        }
    }
}

fn main() {
    let mut query = String::new();
    let mut path = String::new();
    parse_args(&mut query, &mut path);

    let mut contents = String::new();
    read_file(&path, &mut contents);

    let mut scan_result: Vec<(usize, &str)> = Vec::new();
    scan_contents(&query, &contents, &mut scan_result);
    for (i, line) in scan_result {
        println!("{}:{}", i, line);
    }
}
