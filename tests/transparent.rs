use errxiom::{Diagnose, Diagnosis, ErrorCode};
use std::borrow::Cow;
use std::cell::Cell;

#[derive(Debug, thiserror::Error)]
#[error("inner")]
struct Inner(Cell<usize>);

impl Diagnose for Inner {
    fn code(&self) -> ErrorCode {
        ErrorCode {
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
        Diagnosis::default()
            .failure("Custom")
            .details("Hidden")
            .verbose(false)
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
    assert_eq!(report.details.as_deref(), Some("Hidden"));
    assert_eq!(format!("{report:#}"), "ERROR Custom");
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
        assert_eq!(format!("{:#}", error.diagnose()), "ERROR Custom");
    }
    assert_eq!(Group::Local.diagnose().to_string(), "ERROR [APP-001]");
    assert_eq!(
        Group::Missing.diagnose().compact().to_string(),
        "ERROR [APP] | Missing configuration"
    );
}
