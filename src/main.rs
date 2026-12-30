mod auxiliary;
mod exploit;
mod module;
mod payload;
mod post_exploit;
mod registry;
mod utils;

use crate::module::Module;
use registry::Registry;
use std::io::{self, Write};
use std::process;

use crate::module::ModuleError;

struct AppState {
    registry: Registry,
    active_name: Option<String>,
    active_module: Option<Box<dyn Module>>,
}
enum Command {
    Use,
    Run,
    Set,
    List,
    Exit,
}

fn main() {
    let mut active_state = AppState {
        registry: Registry::new(),
        active_name: None,
        active_module: None,
    };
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
                let ligne = buffer.trim();
                if ligne.is_empty() {
                    continue;
                }
                let (key, value) = ligne.split_once(' ').unwrap_or((ligne, ""));
                let value = value.trim();

                let is_finish = handle_input(key, value, &mut active_state);
                if is_finish { break } else { continue }
            }
            Err(e) => {
                eprintln!("IO error: {}", e);
                process::exit(3);
            }
        }
    }
}

fn handle_input(key: &str, value: &str, state: &mut AppState) -> bool {
    match parse_cmd(key) {
        Some(Command::Exit) => return true,
        Some(Command::List) => match value {
            "keys" => println!("{}", list_cmd().join("\n")),
            "modules" => {
                for entry in state.registry.list("") {
                    println!("{entry}");
                }
            }
            "args" => match &state.active_module {
                Some(module) => {
                    for arg in module.list_args() {
                        println!("{arg}");
                    }
                }
                None => eprintln!("no active module (use `use <module>` first)"),
            },
            "" => eprintln!("usage: list <keys|modules|args>"),
            _ => eprintln!("unknown list target '{value}' (expected: keys, modules, args)"),
        },
        Some(Command::Use) => {
            if let Some(module) = state.registry.create(value) {
                state.active_name = Some(module.name().to_string());
                state.active_module = Some(module);
            } else {
                eprintln!("module introuvable");
            }
        }
        Some(Command::Set) => match state.active_module.as_mut() {
            Some(module) => {
                let Some((param_key, param_val)) = value.split_once(' ') else {
                    eprintln!("usage: set <arg> <value>");
                    return false;
                };
                let param_val = param_val.trim();
                match module.set_param(param_key, param_val) {
                    Ok(()) => println!("{param_key} => {param_val}"),
                    Err(e) => eprintln!("{e}"),
                }
            }
            None => eprintln!("Aucun module actif."),
        },
        Some(Command::Run) => match state.active_module.as_mut() {
            Some(m) => {
                if let Err(e) = m.run() {
                    eprintln!("{e}");
                }
            }
            None => eprintln!("Aucun module actif."),
        },
        _ => eprintln!("{}", ModuleError::InvalidOption(key.to_string())),
    }
    false
}

/// cmds
fn parse_cmd(cmd: &str) -> Option<Command> {
    match cmd.trim().to_lowercase().as_str() {
        "use" => Some(Command::Use),
        "set" => Some(Command::Set),
        "run" => Some(Command::Run),
        "list" => Some(Command::List),
        "exit" => Some(Command::Exit),
        _ => None,
    }
}

fn list_cmd() -> &'static [&'static str] {
    &[
        "use <module>",
        "set <arg> <value>",
        "run",
        "list keys|modules|args",
        "exit",
    ]
}
