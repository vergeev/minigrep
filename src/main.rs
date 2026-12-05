use std::env;
use std::fs::File;
use std::io::Read;

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let path = &args[2];

    let mut file = File::open(path).unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();

    let lines: Vec<&str> = contents.split("\n").collect();
    for (i, line) in lines.iter().enumerate() {
        if line.contains(query) {
            println!("{}:{}", i + 1, line);
        }
    }
}
