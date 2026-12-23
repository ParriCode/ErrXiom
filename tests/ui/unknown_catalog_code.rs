#[derive(Debug, thiserror::Error, errxiom::Diagnose)]
#[category("MATH")]
enum MathError {
    #[code(1)]
    #[error("zero denominator")]
    DivisionByZero,
}

fn main() {
    let _ = MathError::MATH_001;
    let _ = MathError::MATH_999;
}
