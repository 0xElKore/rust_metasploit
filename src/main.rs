mod auxiliary;
mod exploit;
mod module;
mod payload;
mod post_exploit;
mod registry;
mod utils;

use registry::Registry;
use std::io::{self, Write};
use std::process;

fn main() {
    let registry = Registry::new();
    let mut buffer = String::new();

    println!("Welcome to Rust MetaSploit");

    loop {
        print!("Rustsploit > ");
        if let Err(e) = io::stdout().flush() {
            eprintln!("IO error: {}", e);
            process::exit(2);
        }

        buffer.clear();
        match io::stdin().read_line(&mut buffer) {
            Ok(0) => break, // EOF (Ctrl+D)
            Ok(_) => {
                let input = buffer.trim();
                if input.is_empty() {
                    continue;
                }
                if input == "exit" {
                    break;
                }
                handle_input(input, &registry);
            }
            Err(e) => {
                eprintln!("IO error: {}", e);
                process::exit(3);
            }
        }
    }
}

fn handle_input(input: &str, registry: &Registry) {
    match registry.get(input) {
        Some(module) => module.run(),
        None => eprintln!("module not found"),
    }
}
