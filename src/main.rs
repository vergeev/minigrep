use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    dbg!(&args);

    let query = &args[1];
    let path = &args[2];
    dbg!(&query);
    dbg!(&path);
}
