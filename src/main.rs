use std::env;

fn main() {
    let args = env::args().collect::<Vec<String>>();
    dbg!(&args);
    assert_eq!(args.len(), 3, "Usage: <program> <file_path> <query>");
    let file_path = &args[1];
    println!("File path: {}", file_path);
    let query = &args[2];
    println!("Query: {}", query);
}
