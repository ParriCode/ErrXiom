//! Divide two integers and format the action only when division fails.
//! Run with `cargo run --example example-02 -- 10 0 --verbose`.
mod support;
use errxiom::{Diagnose, ResultExt, lfmt};
use std::process::ExitCode;
use support::{MathError, divide};

fn calculate(args: &[String]) -> errxiom::Result<f64> {
    let [a, b] = args else {
        return Err(MathError::InvalidOperands
            .diagnose()
            .failure("Could not read the operands"));
    };
    let a = a
        .parse()
        .context_as(MathError::InvalidOperands, "Could not read the dividend")?;
    let b = b
        .parse()
        .context_as(MathError::InvalidOperands, "Could not read the divisor")?;
    // Only validated numbers reach the public heading. Format it on failure.
    divide(a, b).context_as(
        MathError::DivisionByZero,
        lfmt!("Could not divide {a} by {b}"),
    )
}

fn main() -> ExitCode {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let verbose = args.iter().any(|a| a == "-v" || a == "--verbose");
    args.retain(|a| a != "-v" && a != "--verbose");
    match calculate(&args) {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", error.verbose(verbose));
            ExitCode::FAILURE
        }
    }
}
