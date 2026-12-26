use std::io;
use std::io::Write;
use std::process;
mod auxiliary;
mod exploit;
mod module;
mod payload;
mod post_exploit;
mod registry;

fn main() {
    let mut buffer = String::new();
    println!("Welcome to Rust MetaSploit");

    while buffer.trim() != "exit" {
        buffer.clear();
        print!("Rustsploit > ");

        if let Err(e) = io::stdout().flush() {
            eprintln!("error IO {}", e);
            process::exit(2);
        }

        if let Err(e) = io::stdin().read_line(&mut buffer) {
            eprintln!("IO erreur  :{}", e);
            process::exit(3);
        }
        println!("you tiped  :{} ", buffer.trim());
    }

    return;
}
