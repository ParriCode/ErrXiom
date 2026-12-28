//! Check the JSON export, including its absent-field policy.
#![cfg(feature = "json")]
use errxiom::{Diagnose, Diagnosis, ErrorCode, ResultExt};

const FAILURE: &str = "Open \"A, B\" & <Guía>";
const DETAIL: &str = "NotFound";

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("DOC")]
enum Document {
    #[code(9)]
    #[error("private_marker")]
    #[solution("Check the path.")]
    #[details("NotFound")]
    Missing,
}

fn sample() -> Diagnosis {
    Err::<(), _>(Document::Missing)
        .diagnose_as(Document::Missing)
        .context(FAILURE)
        .unwrap_err()
}

#[test]
fn json_preserves_types_and_uses_null_for_absence() {
    let d = sample();
    for (text, details) in [
        (d.to_json().unwrap(), None),
        (d.to_json_verbose().unwrap(), Some(DETAIL)),
    ] {
        let data: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            data,
            serde_json::json!({"code":"DOC-009","category":"DOC","id":9,"failure":FAILURE,"reason":null,"solution":"Check the path.","details":details,"source_type":details.map(|_| std::any::type_name::<Document>()),"source_message":details.map(|_| "private_marker")})
        );
    }
}

#[test]
fn json_preserves_partial_and_absent_identifiers() {
    let mut d = sample();
    for (identity, code) in [
        (
            &ErrorCode {
                category: Some("DOC"),
                id: None,
            },
            Some("DOC"),
        ),
        (
            &ErrorCode {
                category: None,
                id: Some(0),
            },
            Some("000"),
        ),
        (Default::default(), None),
    ] {
        d.code = identity;
        let ErrorCode { category, id } = identity;
        let record: serde_json::Value = serde_json::from_str(&d.to_json().unwrap()).unwrap();
        for (key, value) in [
            ("category", serde_json::json!(category)),
            ("id", serde_json::json!(id)),
            ("code", serde_json::json!(code)),
        ] {
            assert_eq!(record.get(key), Some(&value));
        }
    }
}
