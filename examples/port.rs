use errxiom::Diagnose;
use std::{env, num::ParseIntError, process::ExitCode};
use thiserror::Error;

#[derive(Debug, Error, Diagnose)]
#[category("CLI")]
enum CliError {
    #[code(1)]
    #[error("Invalid port: {0}")]
    #[failure("Could not set the server port")]
    #[reason("The port must be a whole number between 0 and 65535.")]
    #[solution("Try a port such as 8080.")]
    #[details("Invalid port: {0}")]
    InvalidPort(#[from] ParseIntError),
}

fn parse_port(input: &str) -> Result<u16, CliError> {
    Ok(input.parse()?)
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let input = args.next().unwrap_or_else(|| "8080".into());
    errxiom::configure()
        .verbose(args.any(|arg| arg == "--verbose"))
        .apply();

    match parse_port(&input) {
        Ok(port) => {
            println!("Selected port {port}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", error.diagnose());
            ExitCode::FAILURE
        }
    }
}
