//! Check the Serde views with only the `serde` feature enabled.
#![cfg(feature = "serde")]
use errxiom::{Diagnose, Diagnosis, DiagnosisView, ResultExt};
use serde_json::{Value, json};

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("DOC")]
enum Document {
    #[code(9)]
    #[error("private_marker")]
    #[failure("Could not open the note")]
    #[solution("Check the path.")]
    #[details("NotFound")]
    Missing,
}

fn sample() -> Diagnosis {
    Err::<(), _>(Document::Missing)
        .diagnose_as(Document::DOC_009)
        .unwrap_err()
}

fn value(view: DiagnosisView<'_>) -> Value {
    serde_json::to_value(view).unwrap()
}

#[test]
fn public_view_never_includes_technical_data() {
    let expected = json!({
        "code": "DOC-009", "category": "DOC", "id": 9,
        "failure": "Could not open the note", "reason": null,
        "solution": "Check the path.", "details": null,
        "source_type": null, "source_message": null
    });
    for d in [
        sample(),
        sample().verbose(true),
        sample().show_all(),
        sample().source_visible(true),
    ] {
        assert_eq!(value(d.public_view()), expected);
    }
}

#[test]
fn public_view_respects_hidden_fields() {
    let d = sample().category_visible(false).solution_visible(false);
    let data = value(d.public_view());
    assert_eq!(data["code"], "009");
    assert!(data["category"].is_null() && data["solution"].is_null());
    let hidden = value(sample().hide_all().public_view());
    assert!(hidden.as_object().unwrap().values().all(Value::is_null));
}

#[test]
fn verbose_view_includes_technical_data_unless_disabled() {
    let d = sample();
    let data = value(d.verbose_view());
    assert_eq!(data["details"], "NotFound");
    assert_eq!(data["source_type"], std::any::type_name::<Document>());
    assert_eq!(data["source_message"], "private_marker");

    let partial = value(d.clone().source_visible(false).verbose_view());
    assert_eq!(partial["details"], "NotFound");
    assert!(partial["source_type"].is_null() && partial["source_message"].is_null());

    let disabled = d.verbose(false);
    assert_eq!(
        value(disabled.verbose_view()),
        value(disabled.public_view())
    );
}

#[cfg(feature = "json")]
#[test]
fn views_match_the_json_exports() {
    let d = sample();
    assert_eq!(
        serde_json::to_string(&d.public_view()).unwrap(),
        d.to_json().unwrap()
    );
    assert_eq!(
        serde_json::to_string(&d.verbose_view()).unwrap(),
        d.to_json_verbose().unwrap()
    );
}
