//! Shared catalog for both arithmetic examples.
use errxiom::Diagnose;

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("MATH")]
pub enum MathError {
    #[code(1)]
    #[error("zero denominator")]
    #[failure("Could not divide")]
    #[reason("Division by zero is undefined.")]
    #[solution("Use a non-zero divisor.")]
    #[details("Arithmetic division with a zero denominator.")]
    DivisionByZero,

    #[code(2)]
    #[error("invalid operands")]
    #[failure("Could not read the operands")]
    #[reason("Division requires two unsigned 32-bit integers.")]
    #[solution("Try two numbers such as 10 and 2.")]
    #[details("Expected two u32 operands.")]
    InvalidOperands,
}

/// Floating-point division would silently return infinity or NaN for zero.
pub fn divide(a: u32, b: u32) -> Result<f64, MathError> {
    if b == 0 {
        return Err(MathError::DivisionByZero);
    }
    Ok(f64::from(a) / f64::from(b))
}
