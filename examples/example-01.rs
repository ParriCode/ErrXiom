//! Two operations share one catalog entry. Neither knows the output mode.
//! Run with `cargo run --example example-01`.
mod support;
use errxiom::{Diagnose, ResultExt};
use support::{MathError, divide};

fn average(total: u32, count: u32) -> errxiom::Result<f64> {
    divide(total, count).context_as(MathError::DivisionByZero, "Could not calculate the average")
}

fn speed(distance: u32, seconds: u32) -> errxiom::Result<f64> {
    divide(distance, seconds).context_as(MathError::DivisionByZero, "Could not calculate the speed")
}

fn main() {
    // Compare the default action with two operation-specific actions.
    println!("{}", MathError::DivisionByZero.diagnose());
    for result in [average(10, 0), speed(100, 0)] {
        if let Err(error) = result {
            println!("{}", error);
        }
    }
    // Editing one diagnosis leaves the catalog entry intact.
    let input = MathError::InvalidOperands
        .diagnose()
        .failure("Could not read the sample")
        .reason("The sample is empty.")
        .solution("Provide two integers.")
        .details("No operands supplied.");
    println!("{input:#}");
}
