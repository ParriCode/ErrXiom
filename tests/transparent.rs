use errxiom::{Diagnose, Diagnosis, ErrorCode, ResultExt};
use std::borrow::Cow;
use std::cell::Cell;

#[derive(Debug, thiserror::Error)]
#[error("inner")]
struct Inner(Cell<usize>);

impl Diagnose for Inner {
    fn code(&self) -> &'static ErrorCode {
        &ErrorCode {
            category: Some("IO"),
            id: Some(7),
        }
    }
    fn failure(&self) -> Option<Cow<'static, str>> {
        Some("Open".into())
    }
    fn reason(&self) -> Option<Cow<'static, str>> {
        Some("Missing".into())
    }
    fn solution(&self) -> Option<Cow<'static, str>> {
        Some("Retry".into())
    }
    fn details(&self) -> Option<String> {
        Some("Read".into())
    }
    fn diagnose(&self) -> Diagnosis {
        self.0.set(self.0.get() + 1);
        let mut report = Diagnosis::default()
            .failure("Custom")
            .details("Hidden")
            .verbose(false);
        report.code = &ErrorCode {
            category: Some("CUSTOM"),
            id: Some(10),
        };
        report
    }
}

#[derive(Debug, thiserror::Error, Diagnose)]
enum Wrapper {
    #[error(transparent)]
    #[diagnose(transparent)]
    Io(#[from] Inner),
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("APP")]
enum App {
    #[error(transparent)]
    #[diagnose(transparent)]
    Wrapped { source: Wrapper },
    #[error("bad input")]
    #[code(7)]
    #[failure("Invalid {0}")]
    #[details("Check {0}")]
    Local(u8),
}

#[test]
fn nested_accessors_do_not_construct_reports() {
    let e = App::Wrapped {
        source: Inner(Cell::new(0)).into(),
    };
    assert_eq!(e.code().to_string(), "IO-007");
    assert_eq!(e.failure().as_deref(), Some("Open"));
    assert_eq!(e.reason().as_deref(), Some("Missing"));
    assert_eq!(e.solution().as_deref(), Some("Retry"));
    assert_eq!(e.details().as_deref(), Some("Read"));
    let App::Wrapped {
        source: Wrapper::Io(inner),
    } = &e
    else {
        unreachable!()
    };
    assert_eq!(inner.0.get(), 0);
    let report = e.diagnose();
    assert_eq!(inner.0.get(), 1);
    assert_eq!(report.detail_text(), Some("Hidden"));
    assert_eq!(format!("{report:#}"), "ERROR [CUSTOM-010] Custom");
}

#[test]
fn local_variant_keeps_its_own_category_and_messages() {
    let report = App::Local(3).diagnose();
    assert_eq!(
        format!("{:#}", report.compact()),
        "ERROR [APP-007] Invalid 3 | Check 3"
    );
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[error(transparent)]
#[diagnose(transparent)]
#[category("APP")]
enum Group {
    Io(#[from] Inner),
    Nested {
        source: Wrapper,
    },
    #[error("local")]
    #[code(1)]
    Local,
    #[error("missing")]
    #[reason("Missing configuration")]
    Missing,
}

#[test]
fn enum_default_forwards_unless_a_variant_defines_its_own_diagnostic() {
    let io = Group::from(Inner(Cell::new(0)));
    let nested = Group::Nested {
        source: Inner(Cell::new(0)).into(),
    };
    for error in [io, nested] {
        assert_eq!(error.to_string(), "inner");
        assert_eq!(error.code().to_string(), "IO-007");
        assert_eq!(
            format!("{:#}", error.diagnose()),
            "ERROR [CUSTOM-010] Custom"
        );
    }
    assert_eq!(Group::Local.diagnose().to_string(), "ERROR [APP-001]");
    assert_eq!(
        Group::Missing.diagnose().compact().to_string(),
        "ERROR [APP] | Missing configuration"
    );
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[error(transparent)]
#[diagnose(transparent)]
enum Context {
    #[diagnose(transparent)]
    #[reason("Could not read {source}")]
    Read { source: Inner },

    #[diagnose(transparent)]
    #[failure("Load {0}")]
    #[solution("Select another file")]
    #[details("Technical context")]
    Load(Inner),
}

#[test]
fn transparent_overrides_keep_the_rest_of_the_custom_report() {
    let error = Context::Read {
        source: Inner(Cell::new(0)),
    };
    assert_eq!(error.reason().as_deref(), Some("Could not read inner"));
    let Context::Read { source } = &error else {
        unreachable!()
    };
    assert_eq!(source.0.get(), 0);

    let report = error.diagnose();
    assert_eq!(source.0.get(), 1);
    assert_eq!(report.code.to_string(), "CUSTOM-010");
    assert_eq!(report.failure.as_deref(), Some("Custom"));
    assert_eq!(report.reason.as_deref(), Some("Could not read inner"));
    assert_eq!(report.detail_text(), Some("Hidden"));
    assert!(!format!("{report:#}").contains("Hidden"));

    let error = Context::Load(Inner(Cell::new(0)));
    let report = error.diagnose();
    assert_eq!(report.failure.as_deref(), Some("Load inner"));
    assert_eq!(report.solution.as_deref(), Some("Select another file"));
    assert_eq!(report.detail_text(), Some("Technical context"));
    assert!(!format!("{report:#}").contains("Technical context"));
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("READ")]
enum ReadError {
    #[code(1)]
    #[error("read failed")]
    #[reason("File missing.")]
    #[solution("Check the path.")]
    #[details("NotFound")]
    Missing,
}

#[derive(Debug, thiserror::Error, Diagnose)]
enum ImportError {
    #[error("{0}")]
    #[diagnose(transparent)]
    #[solution("Restore the import file.")]
    Read(#[from] Diagnosis),
}

#[test]
fn transparent_override_preserves_the_action_and_original_code() {
    fn import() -> Result<(), ImportError> {
        Err::<(), _>(ReadError::Missing)
            .diagnose_as(ReadError::READ_001)
            .context("Import failed")?;
        Ok(())
    }
    let d = import().unwrap_err().diagnose();
    assert_eq!(d.code.to_string(), "READ-001");
    assert_eq!(d.failure.as_deref(), Some("Import failed"));
    assert_eq!(d.reason, ReadError::Missing.reason());
    assert_eq!(d.solution.as_deref(), Some("Restore the import file."));
    assert_eq!(d.detail_text(), ReadError::Missing.details().as_deref());
}
