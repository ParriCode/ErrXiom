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
fn codes_combine_the_category_and_the_number() {
    assert_eq!(MathError::Zero.code().to_string(), "MATH-001");
    assert_eq!(MathError::Zero.reason().as_deref(), Some("Zero divisor"));
    assert_eq!(MathError::Overflow.code().to_string(), "MATH-1000");
    assert_eq!(Other::Invalid.code().to_string(), "MATH-001");
    assert_eq!(MathError::Unknown.code().id, None);
    assert_eq!(MathError::Input(3).code().id, Some(2));
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[error("missing")]
#[category("FILE-IO")]
enum Hyphenated {
    #[code(1)]
    Missing,
}

#[test]
fn categories_need_not_be_valid_rust_names() {
    assert_eq!(Hyphenated::Missing.code().to_string(), "FILE-IO-001");
    assert_eq!(Hyphenated::MISSING_CODE, *Hyphenated::Missing.code());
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

#[derive(Debug, thiserror::Error, Diagnose)]
#[error("generic")]
#[category("GEN")]
enum Generic<'a, T: std::fmt::Display + std::fmt::Debug> {
    #[code(1)]
    #[failure("Bad {0}")]
    Value(T),
    #[code(2)]
    Text(&'a str),
    #[details("only here")]
    Uncoded,
}

#[test]
fn generic_enums_share_code_constants_and_fall_back_to_the_category() {
    let value = Generic::Value(3).diagnose();
    assert_eq!(*value.code, Generic::<u8>::VALUE_CODE);
    assert_eq!(value.failure.as_deref(), Some("Bad 3"));
    assert_eq!(value.detail_text(), None);
    let text = Generic::<u8>::Text("a");
    assert_eq!(text.code().to_string(), "GEN-002");
    assert_eq!(text.failure(), None);
    let uncoded = Generic::<u8>::Uncoded.diagnose();
    assert_eq!(uncoded.code.to_string(), "GEN");
    assert_eq!(uncoded.detail_text(), Some("only here"));
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[error("plain")]
enum Plain {
    Only,
}

#[test]
fn an_enum_without_attributes_uses_the_trait_defaults() {
    let report = Err::<(), _>(Plain::Only).diagnose().unwrap_err();
    assert!(report.code.is_empty());
    assert_eq!(report.to_string(), "ERROR");
    let report = Err::<(), _>(Plain::Only)
        .diagnose()
        .context("Load")
        .unwrap_err();
    assert_eq!(report.to_string(), "ERROR Load");
}

#[test]
fn replacing_the_action_skips_the_failure_template() {
    #[derive(Debug)]
    struct Unprintable;
    impl std::fmt::Display for Unprintable {
        fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            panic!("the replaced failure was formatted")
        }
    }
    #[derive(Debug, thiserror::Error, Diagnose)]
    #[error("local")]
    enum Local {
        #[failure("Open {0}")]
        Open(Unprintable),
    }
    let report = Err::<(), _>(std::fmt::Error)
        .context_as(Local::Open(Unprintable), "Load")
        .unwrap_err();
    assert_eq!(report.failure.as_deref(), Some("Load"));
}

#[test]
fn codes_lists_own_codes_in_declaration_order() {
    assert_eq!(
        MathError::CODES,
        [
            MathError::OVERFLOW_CODE,
            MathError::ZERO_CODE,
            MathError::INPUT_CODE
        ]
    );
    assert_eq!(Generic::<u8>::CODES.len(), 2);
    // Transparent variants belong to the inner enum.
    assert!(Wrapper::CODES.is_empty());
    assert!(Plain::CODES.is_empty());
}
