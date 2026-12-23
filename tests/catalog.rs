use errxiom::Diagnose;

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("MATH")]
enum MathError {
    #[error("overflow")]
    #[code(1000)]
    Overflow,
    #[error("zero")]
    #[code(1)]
    #[reason("Zero divisor")]
    Zero,
    #[error("unknown")]
    Unknown,
    #[error("input {0}")]
    #[code(2)]
    Input(u32),
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("MATH")]
enum Other {
    #[code(1)]
    #[error("other")]
    Invalid,
}

#[test]
fn constants_are_typed_and_scoped_to_the_enum() {
    const ZERO: MathError = MathError::MATH_001;
    assert!(matches!(ZERO, MathError::Zero));
    assert_eq!(ZERO.code().to_string(), "MATH-001");
    assert_eq!(ZERO.reason().as_deref(), Some("Zero divisor"));
    assert!(matches!(MathError::MATH_1000, MathError::Overflow));
    assert!(matches!(Other::MATH_001, Other::Invalid));
    assert_eq!(MathError::Unknown.code().id, None);
    assert_eq!(MathError::Input(3).code().id, Some(2));
}
