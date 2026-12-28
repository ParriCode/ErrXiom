//! Map a port parsing error to a fixed catalog entry and inspect its source.
//! Run with `cargo run --example example-03 -- 70000 --verbose`.

use errxiom::{Diagnose, ResultExt};
use std::{env, process::ExitCode};
use thiserror::Error;

#[derive(Debug, Error, Diagnose)]
#[category("CLI")]
enum CliError {
    #[code(1)]
    #[error("Invalid port")]
    #[failure("Could not set the server port")]
    #[reason("The port must be a whole number between 0 and 65535.")]
    #[solution("Try a port such as 8080.")]
    #[details("Invalid port: expected an unsigned 16-bit integer.")]
    InvalidPort,
}

fn parse_port(input: &str) -> errxiom::Result<u16> {
    input.parse().diagnose_as(CliError::InvalidPort)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let verbose = args.iter().any(|a| a == "-v" || a == "--verbose");
    let input = args
        .iter()
        .find(|a| *a != "-v" && *a != "--verbose")
        .map_or("8080", String::as_str);
    match parse_port(input) {
        Ok(port) => {
            println!("Selected port {port}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", error.verbose(verbose));
            ExitCode::FAILURE
        }
    }
}
