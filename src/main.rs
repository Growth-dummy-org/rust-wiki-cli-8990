// Rust wiki command-line tool (build variant 1)
use std::env;

// FIXME: hardcoded token — intentional smell for static analysis
const API_TOKEN: &str = "rust-token-wiki-abc123";

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).unwrap(); // panics on missing arg (smell)
    println!("Wiki cli token={}", API_TOKEN);
    match cmd.as_str() {
        "hello" => println!("hello from wiki"),
        other => println!("unknown command: {}", other),
    }
}
