use errxiom::{Diagnose, Diagnosis, ErrorCode, ResultExt};
use std::collections::HashSet;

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

#[derive(Debug, thiserror::Error, Diagnose)]
#[error("shape")]
#[allow(dead_code, non_camel_case_types)]
enum Shapes {
    #[code(0)]
    HTTPError,
    #[code(1)]
    Http2Timeout {
        seconds: u32,
    },
    #[code(2)]
    r#type,
    #[code(3)]
    Already_Split(u8),
    Uncoded,
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[error(transparent)]
#[diagnose(transparent)]
enum Wrapper {
    Math(#[from] MathError),
}

#[test]
fn code_constants_cover_every_coded_variant() {
    const INPUT: ErrorCode = MathError::INPUT_CODE;
    assert_eq!(INPUT.to_string(), "MATH-002");
    assert_eq!(MathError::ZERO_CODE, *MathError::Zero.code());
    assert_eq!(MathError::OVERFLOW_CODE.id, Some(1000));
    // Names follow the variant. The category is optional.
    for (code, id) in [
        (Shapes::HTTP_ERROR_CODE, 0),
        (Shapes::HTTP2_TIMEOUT_CODE, 1),
        (Shapes::TYPE_CODE, 2),
        (Shapes::ALREADY_SPLIT_CODE, 3),
    ] {
        assert_eq!((code.category, code.id), (None, Some(id)));
    }
}

#[test]
fn code_constants_match_a_propagated_diagnosis() {
    fn status(d: &Diagnosis) -> u16 {
        match *d.code {
            MathError::ZERO_CODE => 400,
            MathError::INPUT_CODE => 422,
            _ => 500,
        }
    }
    let zero = Err::<(), _>(MathError::Zero)
        .diagnose()
        .context("Could not divide")
        .unwrap_err();
    assert_eq!(status(&zero), 400);
    // Hiding the code affects output, not its identity.
    assert_eq!(status(&zero.hide_all()), 400);
    assert_eq!(status(&MathError::Input(3).diagnose()), 422);
    assert_eq!(status(&Wrapper::from(MathError::Zero).diagnose()), 400);
    assert_eq!(status(&MathError::Unknown.diagnose()), 500);
    assert_eq!(status(&Diagnosis::default()), 500);
}

#[test]
fn codes_compare_hash_and_sort_by_category_and_id() {
    // The same category and ID identify the same code across enums.
    assert_eq!(Other::INVALID_CODE, MathError::ZERO_CODE);
    assert_ne!(Shapes::HTTP2_TIMEOUT_CODE, MathError::ZERO_CODE);

    let unique = HashSet::from([
        MathError::ZERO_CODE,
        Other::INVALID_CODE,
        MathError::INPUT_CODE,
    ]);
    assert_eq!(unique.len(), 2);

    let mut codes = [
        MathError::OVERFLOW_CODE,
        MathError::ZERO_CODE,
        Shapes::HTTP2_TIMEOUT_CODE,
        ErrorCode::default(),
    ];
    codes.sort();
    assert_eq!(
        codes.map(|code| code.to_string()),
        ["", "001", "MATH-001", "MATH-1000"]
    );
}
