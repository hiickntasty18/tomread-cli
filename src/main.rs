//! tomread - read specific keys from a TOML file and report their types.

mod lookup;
mod parser;

use std::env;
use std::fs;
use std::process::ExitCode;

const USAGE: &str = "usage: tomread <file.toml> <key> [key ...]";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", USAGE);
        return ExitCode::from(2);
    }
    let path = &args[0];
    let keys = &args[1..];
    if keys.is_empty() {
        eprintln!("{}", USAGE);
        return ExitCode::from(2);
    }
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("{}: {}", path, err);
            return ExitCode::from(1);
        }
    };
    let document = match parser::parse(&text) {
        Ok(doc) => doc,
        Err(err) => {
            eprintln!("{}: {}", path, err);
            return ExitCode::from(1);
        }
    };
    let mut status = ExitCode::SUCCESS;
    for key in keys {
        match lookup::resolve(&document, key) {
            Ok(value) => println!("{} = {} ({})", key, value.render(), value.type_name()),
            Err(err) => {
                eprintln!("{}: {}", key, err);
                status = ExitCode::from(3);
            }
        }
    }
    status
}
