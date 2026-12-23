//! Derive a diagnostic from a single variant and print its failure message.
//! Run with `cargo run --example example-00`.

#[derive(Debug, thiserror::Error, errxiom::Diagnose)]
#[category("MATH")]
enum MathError {
    #[error("division by zero")]
    #[failure("Could not divide by zero")]
    DivisionByZero,
}

fn main() {
    use errxiom::Diagnose;
    let error = MathError::DivisionByZero;
    println!("{}", error.diagnose());
}
