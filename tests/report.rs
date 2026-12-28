//! Conversion to a standalone diagnosis.
use errxiom::{Diagnose, Diagnosis, ResultExt, lfmt};
use std::{cell::Cell, error::Error, io};

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("MATH")]
enum MathError {
    #[code(1)]
    #[error("private_marker")]
    #[failure("Could not divide")]
    #[reason("Division by zero is undefined.")]
    #[solution("Use a non-zero divisor.")]
    #[details("Zero denominator.")]
    DivisionByZero,
}

fn divide(a: u32, b: u32) -> Result<f64, MathError> {
    if b == 0 {
        return Err(MathError::DivisionByZero);
    }
    Ok(f64::from(a) / f64::from(b))
}

fn average(total: u32, count: u32) -> errxiom::Result<f64> {
    let value = divide(total, count)
        .context_as(MathError::DivisionByZero, "Could not calculate the average")?;
    Ok(value)
}

#[test]
fn success_preserves_the_value_and_skips_lazy_context() {
    assert_eq!(average(9, 2).unwrap(), 4.5);
    fn unexpected() -> String {
        panic!("context must not run on success")
    }
    let value = divide(0, 7).context_as(MathError::DivisionByZero, lfmt!("{}", unexpected()));
    assert_eq!(
        divide(0, 7).context(lfmt!("{}", unexpected())).unwrap(),
        0.0
    );
    assert_eq!(value.unwrap(), 0.0);
}

#[test]
fn question_mark_propagates_only_the_diagnosis() {
    let d: Diagnosis = average(10, 0).unwrap_err();
    assert!(d.source().is_none());
    assert!(!d.to_string().contains("private_marker"));
    let plain = "ERROR [MATH-001] Could not calculate the average\n\n  Reason\n    Division by zero is undefined.\n\n  Solution\n    Use a non-zero divisor.";
    assert_eq!(d.to_string(), plain);
    assert_eq!(
        format!("{d:#}"),
        format!(
            "{plain}\n\n  Technical details\n    Zero denominator.\n\n  Source\n    {}\n    private_marker",
            std::any::type_name::<MathError>()
        )
    );
}

#[test]
fn dynamic_context_runs_once_even_when_rendered_twice() {
    let calls = Cell::new(0);
    let name = String::from("speed");
    let error = divide(10, 0)
        .context_as(
            MathError::DivisionByZero,
            lfmt!("Could not calculate {}", {
                calls.set(calls.get() + 1);
                name
            }),
        )
        .unwrap_err();
    assert_eq!(calls.get(), 1);
    for _ in 0..2 {
        let d = &error;
        assert!(d.to_string().contains("Could not calculate speed"));
        assert_eq!(d.failure.as_deref(), Some("Could not calculate speed"));
        assert_eq!(d.code.to_string(), "MATH-001");
    }
    assert_eq!(calls.get(), 1);
}

#[test]
fn final_overrides_are_local_and_preserve_identity() {
    let error = average(10, 0).unwrap_err();
    let edited = error
        .clone()
        .failure("Statistics unavailable")
        .reason("The sample is empty.")
        .solution("Provide a measurement.")
        .details("count = 0")
        .verbose(false);
    assert_eq!(
        edited.compact().to_string(),
        "ERROR [MATH-001] Statistics unavailable | The sample is empty. | Provide a measurement."
    );
    assert!(!format!("{edited:#}").contains("count = 0"));
    assert!(edited.verbose(true).to_string().contains("count = 0"));
    assert_eq!(
        error.failure.as_deref(),
        Some("Could not calculate the average")
    );
    assert_eq!(
        MathError::DivisionByZero.failure().as_deref(),
        Some("Could not divide")
    );
    assert_eq!(error.detail_text(), Some("Zero denominator."));
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("IO")]
enum FileError {
    #[code(1)]
    #[error("missing file")]
    #[reason("The file does not exist.")]
    #[solution("Check the path.")]
    Missing,
}

#[test]
fn conversion_captures_the_message_and_accepts_owned_actions() {
    let source = io::Error::other("private_marker");
    let d = Err::<(), _>(source)
        .context_as(FileError::Missing, String::from("Open failed"))
        .unwrap_err();
    assert_eq!(d.code.to_string(), "IO-001");
    assert_eq!(d.reason, FileError::Missing.reason());
    assert!(d.source().is_none());
    assert!(format!("{d:#}").contains("private_marker"));
    assert_eq!(
        d.captured_source().unwrap().kind,
        std::any::type_name::<io::Error>()
    );
}

#[test]
fn one_report_supports_independent_concurrent_views() {
    let report = average(10, 0).unwrap_err();
    std::thread::scope(|scope| {
        for verbose in [true, false] {
            let report = &report;
            scope.spawn(move || {
                let d = report.clone().verbose(verbose);
                assert_eq!(format!("{d:#}").contains("Zero denominator."), verbose);
            });
        }
    });
}

#[test]
fn context_without_code_and_repeated_conversion_preserve_the_source() {
    let d = Err::<(), _>(io::Error::other("private\nmessage"))
        .context("Open failed")
        .unwrap_err();
    assert_eq!(d.to_string(), "ERROR Open failed");
    let ptr = d.captured_source().unwrap() as *const _;
    let d = Err::<(), _>(d.source_visible(false))
        .diagnose()
        .context("Retry failed")
        .unwrap_err();
    assert_eq!(format!("{d:#}"), "ERROR Retry failed");
    assert_eq!(d.captured_source().unwrap() as *const _, ptr);
    assert!(
        d.source_visible(true)
            .compact()
            .to_string()
            .contains("private\\nmessage")
    );
}

#[test]
fn own_guidance_and_explicit_entry_keep_default_failure() {
    let own = divide(1, 0).diagnose().unwrap_err();
    let mapped = Err::<(), _>(io::Error::other("bad divisor"))
        .diagnose_as(MathError::DivisionByZero)
        .unwrap_err();
    assert_eq!(own.failure.as_deref(), Some("Could not divide"));
    assert_eq!(own.to_string(), mapped.to_string());
    assert_eq!(mapped.captured_source().unwrap().message, "bad divisor");
}

#[test]
fn technical_data_is_optional_and_reuses_the_source_block() {
    assert!(FileError::Missing.diagnose().technical.is_none());
    let d = Err::<(), _>(io::Error::other("original"))
        .context("Open failed")
        .unwrap_err();
    assert!(d.detail_text().is_none());
    let ptr = d.technical.as_deref().unwrap() as *const _;
    let d = d.details("first").details("second");
    assert_eq!(d.technical.as_deref().unwrap() as *const _, ptr);
    assert_eq!(d.detail_text(), Some("second"));
    assert_eq!(d.captured_source().unwrap().message, "original");

    let mapped = Err::<(), _>(d).diagnose_as(FileError::Missing).unwrap_err();
    assert!(mapped.detail_text().is_none());
    assert_eq!(mapped.captured_source().unwrap().message, "original");

    let details_only = MathError::DivisionByZero.diagnose();
    assert!(details_only.captured_source().is_none());
    let mapped = Err::<(), _>(details_only)
        .diagnose_as(FileError::Missing)
        .unwrap_err();
    assert!(mapped.technical.is_none());
}

#[test]
fn combined_context_skips_interpolated_failure_even_through_delegation() {
    #[derive(Debug)]
    struct Count(std::rc::Rc<Cell<u32>>);

    impl std::fmt::Display for Count {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.0.set(self.0.get() + 1);
            f.write_str("file")
        }
    }

    #[derive(Debug, thiserror::Error, Diagnose)]
    enum Entry {
        #[error("read error")]
        #[failure("Open {0}")]
        #[reason("Missing file")]
        Open(Count),
    }

    #[derive(Debug, thiserror::Error, Diagnose)]
    enum Wrapper {
        #[error(transparent)]
        #[diagnose(transparent)]
        #[solution("Restore it")]
        Read(Entry),
    }

    let calls = std::rc::Rc::new(Cell::new(0));
    let entry = || Wrapper::Read(Entry::Open(Count(calls.clone())));
    let failed = || Err::<(), _>(io::Error::other("original"));
    let d = failed()
        .context_by(|_| entry(), "Import failed")
        .unwrap_err();
    assert_eq!(d.failure.as_deref(), Some("Import failed"));
    assert_eq!(d.reason.as_deref(), Some("Missing file"));
    assert_eq!(d.solution.as_deref(), Some("Restore it"));
    assert_eq!(d.captured_source().unwrap().message, "original");
    assert_eq!(calls.get(), 0);
    let d = failed().diagnose_as(entry()).unwrap_err();
    assert_eq!(d.failure.as_deref(), Some("Open file"));
    assert_eq!(calls.get(), 1);
}

#[test]
fn compact_escapes_control_characters_around_multibyte_text() {
    let d = errxiom::Diagnosis::default().failure("\nñandú\t€\u{85}fin\r");
    assert_eq!(d.compact().to_string(), "ERROR \\nñandú\\t€\\u{85}fin\\r");
}
