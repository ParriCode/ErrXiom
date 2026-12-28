//! Exercise the public derive and display APIs as a downstream application.
use errxiom::{Diagnose, ResultExt};
use std::{borrow::Cow, error::Error, io};
use thiserror::Error;

#[derive(Debug, Error, Diagnose)]
#[category("DOC")]
enum NoteError {
    #[code(1)]
    #[error("Cannot read {path}: {source}")]
    #[failure("Could not open '{path}'")]
    #[reason("The note is missing.")]
    #[solution("Restore {path} or update the link.")]
    Missing {
        path: String,
        #[source]
        source: io::Error,
    },

    #[code(2)]
    #[error("Parser failed")]
    #[reason("Expected {{title}} on line {0}, column {1}. Check line {0}.")]
    Syntax(u32, u32),

    #[code(3)]
    #[error("Internal failure")]
    Internal,

    #[code(1000)]
    #[error("Storage failed")]
    Storage(#[from] io::Error),
}

fn missing(path: &str) -> NoteError {
    NoteError::Missing {
        path: path.into(),
        source: io::Error::new(io::ErrorKind::NotFound, "private_marker"),
    }
}

#[test]
fn interpolates_the_supplied_path_and_preserves_section_order() {
    for path in ["notes/Rust.md", "Guías de uso/{intro}.md"] {
        let d = missing(path).diagnose();
        assert_eq!(
            d.to_string(),
            format!(
                "ERROR [DOC-001] Could not open '{path}'\n\n  Reason\n    The note is missing.\n\n  Solution\n    Restore {path} or update the link."
            )
        );
        assert_eq!(format!("{d:#}"), d.to_string());
        assert!(matches!(d.failure, Some(Cow::Owned(_))));
        assert!(matches!(d.reason, Some(Cow::Borrowed(_))));
    }
}

#[test]
fn thiserror_preserves_the_source_without_exposing_it_in_diagnostics() {
    let error = missing("Guide.md");
    let d = error.diagnose();
    assert!(error.to_string().contains("private_marker"));
    let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert_eq!(source.kind(), io::ErrorKind::NotFound);
    for text in [
        d.to_string(),
        format!("{d:#}"),
        format!("{:#}", d.compact()),
    ] {
        assert!(!text.contains("private_marker"));
    }
}

#[test]
fn question_mark_preserves_thiserror_conversion_and_large_codes() {
    fn read() -> Result<(), NoteError> {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))?
    }
    let error = read().unwrap_err();
    assert_eq!(error.code().to_string(), "DOC-1000");
    assert!(matches!(error, NoteError::Storage(e) if e.kind()==io::ErrorKind::PermissionDenied));
}

#[test]
fn editing_one_diagnosis_leaves_the_error_and_other_sections_intact() {
    let error = missing("Guide.md");
    let mut d = error.diagnose();
    d.failure = Some("Could not scan notes".into());
    d.reason = None;
    d.solution = Some(format!("Restore revision {}", 42).into());
    assert_eq!(
        d.to_string(),
        "ERROR [DOC-001] Could not scan notes\n\n  Solution\n    Restore revision 42"
    );
    assert_eq!(
        d.compact().to_string(),
        "ERROR [DOC-001] Could not scan notes | Restore revision 42"
    );
    assert_eq!(
        error.failure().as_deref(),
        Some("Could not open 'Guide.md'")
    );
    assert!(error.diagnose().reason.is_some());
}

#[test]
fn partial_diagnosis_handles_repeated_tuple_fields_and_escaped_braces() {
    let d = NoteError::Syntax(7, 14).diagnose();
    assert_eq!(
        d.to_string(),
        "ERROR [DOC-002]\n\n  Reason\n    Expected {title} on line 7, column 14. Check line 7."
    );
    assert!(d.failure.is_none() && d.solution.is_none());
}

#[test]
fn raw_field_accepts_both_placeholder_spellings() {
    #[derive(Debug, thiserror::Error, errxiom::Diagnose)]
    enum Input {
        #[error("invalid type")]
        #[failure("Invalid {type} ({r#type})")]
        Invalid { r#type: String },
    }

    let error = Input::Invalid {
        r#type: "port".into(),
    };
    assert_eq!(error.failure().as_deref(), Some("Invalid port (port)"));
}

#[test]
fn absent_sections_leave_only_the_code_until_details_are_requested() {
    let mut d = NoteError::Internal.diagnose();
    assert_eq!(format!("{d:#}"), "ERROR [DOC-003]");
    assert_eq!(d.compact().to_string(), "ERROR [DOC-003]");
    d = d.details("NotFound");
    assert_eq!(d.to_string(), "ERROR [DOC-003]");
    assert_eq!(
        format!("{d:#}"),
        "ERROR [DOC-003]\n\n  Technical details\n    NotFound"
    );
    assert_eq!(format!("{:#}", d.compact()), "ERROR [DOC-003] | NotFound");
}

#[test]
fn compact_escapes_control_characters_in_interpolated_paths() {
    let text = missing("a\nb\tc\x1b.md").diagnose().compact().to_string();
    assert!(text.contains(r"a\nb\tc\u{1b}.md"));
    assert!(!text.chars().any(char::is_control));
}

#[cfg(feature = "color")]
#[test]
fn ansi_labels_are_opt_in_and_respect_verbosity() {
    let mut d = missing("Guide.md").diagnose();
    d = d.details("NotFound");
    assert!(!d.to_string().contains('\x1b'));
    let normal = d.colored().to_string();
    assert!(normal.contains("\x1b["));
    assert!(!normal.contains("NotFound"));
    let verbose = format!("{:#}", d.colored());
    assert!(verbose.contains("Technical details") && verbose.contains("NotFound"));
}

#[test]
fn category_and_code_are_independently_optional() {
    #[derive(Debug, Error, Diagnose)]
    #[category("MATH")]
    enum Math {
        #[error("overflow")]
        #[code(1)]
        Overflow,
        #[error("underflow")]
        Underflow,
    }
    #[derive(Debug, Error, Diagnose)]
    enum Other {
        #[code(1)]
        #[error("invalid")]
        Invalid,
        #[error("empty")]
        Empty,
        #[error("missing")]
        #[failure("Missing input")]
        Missing,
    }

    for (d, category, id, expected) in [
        (
            Math::Overflow.diagnose(),
            Some("MATH"),
            Some(1),
            "ERROR [MATH-001]",
        ),
        (
            Math::Underflow.diagnose(),
            Some("MATH"),
            None,
            "ERROR [MATH]",
        ),
        (Other::Invalid.diagnose(), None, Some(1), "ERROR [001]"),
        (Other::Empty.diagnose(), None, None, "ERROR"),
        (Other::Missing.diagnose(), None, None, "ERROR Missing input"),
    ] {
        assert_eq!((d.code.category, d.code.id), (category, id));
        assert_eq!(d.to_string(), expected);
        assert_eq!(d.compact().to_string(), expected);
        #[cfg(feature = "color")]
        assert_eq!(
            d.colored().to_string(),
            expected.replacen("ERROR", "\x1b[1;31mERROR\x1b[0m", 1)
        );
    }
}

#[test]
fn message_setters_preserve_visibility_and_original_error() {
    let error = NoteError::Syntax(2, 4);
    let original = error.reason();
    let report = error
        .diagnose()
        .failure("Cannot import note")
        .reason_visible(false)
        .reason(format!("Unexpected token on line {}", 2))
        .solution("Check the title")
        .details("Column 4")
        .verbose(false);
    assert_eq!(error.reason(), original);
    assert_eq!(error.failure(), None);
    assert_eq!(report.reason.as_deref(), Some("Unexpected token on line 2"));
    assert_eq!(
        format!("{report:#}"),
        "ERROR [DOC-002] Cannot import note\n\n  Solution\n    Check the title"
    );
    let shown = report
        .reason_visible(true)
        .verbose(true)
        .compact()
        .to_string();
    assert_eq!(
        shown,
        "ERROR [DOC-002] Cannot import note | Unexpected token on line 2 | Check the title | Column 4"
    );
}

#[test]
fn logger_supplies_severity_without_leading_separators() {
    let report = errxiom::Diagnosis::default().error_label_visible(false);
    assert_eq!(report.to_string(), "");
    assert_eq!(report.compact().to_string(), "");
    #[cfg(feature = "color")]
    assert_eq!(report.colored().to_string(), "");
    let report = report.details("offset 42");
    assert_eq!(format!("{report:#}"), "Technical details\n    offset 42");
    assert_eq!(format!("{:#}", report.compact()), "offset 42");
    let report = report.failure("Failed").reason("Missing");
    assert_eq!(report.to_string(), "Failed\n\n  Reason\n    Missing");
    assert_eq!(report.compact().to_string(), "Failed | Missing");
    #[cfg(feature = "color")]
    assert_eq!(
        report.colored().to_string(),
        "Failed\n\n  \x1b[33mReason\x1b[0m\n    Missing"
    );
    #[cfg(feature = "json")]
    assert_eq!(
        report.to_json().unwrap(),
        report.clone().error_label_visible(true).to_json().unwrap()
    );
    assert_eq!(report.hide_all().to_string(), "");
}

#[test]
fn catalog_context_keeps_the_original_typed_error_private() {
    let source = missing("private_marker");
    let report = Err::<(), _>(source)
        .diagnose_as(NoteError::Internal)
        .context("Could not load notes".to_owned())
        .unwrap_err();
    assert!(report.source().is_none());
    let d = report.source_visible(false);
    assert_eq!(d.to_string(), "ERROR [DOC-003] Could not load notes");
    assert_eq!(format!("{d:#}"), d.to_string());
    assert!(d.reason.is_none() && d.solution.is_none() && d.detail_text().is_none());
}
