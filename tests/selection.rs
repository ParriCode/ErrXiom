//! Dynamic selection inspects the original error before source capture.
use errxiom::{Diagnose, ResultExt, lfmt};
use std::{cell::Cell, io, io::ErrorKind};

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("IO")]
enum FileError {
    #[code(1)]
    #[error("missing")]
    #[failure("File missing")]
    #[solution("Check the path.")]
    Missing,
    #[code(2)]
    #[error("denied")]
    #[failure("Access denied")]
    #[solution("Check permissions.")]
    Denied,
    #[code(3)]
    #[error("other")]
    #[failure("Read failed")]
    Other,
}

fn select(error: &io::Error) -> FileError {
    match error.kind() {
        ErrorKind::NotFound => FileError::IO_001,
        ErrorKind::PermissionDenied => FileError::IO_002,
        _ => FileError::IO_003,
    }
}

#[test]
fn selector_preserves_default_guidance_and_original_source() {
    for (kind, id, action) in [
        (ErrorKind::NotFound, 1, "File missing"),
        (ErrorKind::PermissionDenied, 2, "Access denied"),
        (ErrorKind::Interrupted, 3, "Read failed"),
    ] {
        let d = Err::<(), _>(io::Error::new(kind, "original"))
            .diagnose_by(select)
            .unwrap_err();
        assert_eq!(d.code.id, Some(id));
        assert_eq!(d.failure.as_deref(), Some(action));
        let source = d.captured_source().unwrap();
        assert_eq!(source.kind, std::any::type_name::<io::Error>());
        assert_eq!(source.message, "original");
        assert!(!d.to_string().contains("original"));
    }
}

#[test]
fn success_skips_selection_and_formatting() {
    let unexpected = |_: &io::Error| -> FileError { panic!("unexpected selection") };
    let format_action = || -> String { panic!("unexpected formatting") };
    let value = Ok(String::from("data")).diagnose_by(unexpected).unwrap();
    let value = Ok(value)
        .context_by(unexpected, lfmt!("{}", format_action()))
        .unwrap();
    assert_eq!(value, "data");
}

#[test]
fn context_selects_and_formats_once_and_accepts_a_consuming_closure() {
    let calls = Cell::new(0);
    let formats = Cell::new(0);
    let entry = FileError::Denied;
    let d = Err::<(), _>(io::Error::from(ErrorKind::PermissionDenied))
        .context_by(
            |error| {
                calls.set(calls.get() + 1);
                assert_eq!(error.kind(), ErrorKind::PermissionDenied);
                entry
            },
            lfmt!("Open {}", {
                formats.set(formats.get() + 1);
                "settings"
            }),
        )
        .unwrap_err();
    assert_eq!(d.failure.as_deref(), Some("Open settings"));
    assert_eq!(d.solution.as_deref(), Some("Check permissions."));
    assert!(d.to_string().contains("Open settings"));
    assert!(format!("{d:#}").contains("Open settings"));
    assert_eq!((calls.get(), formats.get()), (1, 1));
}

#[test]
fn reclassification_preserves_visibility_and_source() {
    let first = Err::<(), _>(io::Error::other("private"))
        .context("Open failed")
        .unwrap_err()
        .source_visible(false);
    let d = Err::<(), _>(first)
        .context_by(
            |previous| {
                assert_eq!(previous.failure.as_deref(), Some("Open failed"));
                FileError::Other
            },
            "Import failed",
        )
        .unwrap_err();
    assert_eq!(d.captured_source().unwrap().message, "private");
    assert_eq!(format!("{d:#}"), "ERROR [IO-003] Import failed");
}
