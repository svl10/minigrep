use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let query = &args[1];
    let file_path = &args[2];
    let ts = fs::read_to_string(file_path).expect("Make sure file exist");
    println!("{query} {file_path} {ts:?}");
}
