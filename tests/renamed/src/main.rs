//! A downstream CLI that imports ErrXiom under a different name.
use diagnostics::Diagnose;

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("CLI")]
enum Problem {
    #[error("missing input {0}")]
    #[code(1)]
    #[failure("Cannot open {0}")]
    Missing(String),
}

#[derive(Debug, thiserror::Error, Diagnose)]
enum Wrapped {
    #[error(transparent)]
    #[diagnose(transparent)]
    Input(#[from] Problem),
}

#[derive(Debug, thiserror::Error, Diagnose)]
#[error(transparent)]
#[diagnose(transparent)]
#[category("APP")]
enum App {
    Input {
        source: Wrapped,
    },
    #[error("invalid configuration")]
    #[code(2)]
    #[reason("Invalid setting")]
    Config,
}

fn main() {
    let report = Problem::Missing("Guide.md".into()).diagnose();
    assert_eq!(report.to_string(), "ERROR [CLI-001] Cannot open Guide.md");
    // Existing 0.2.0 callers can still customize and render a report.
    let brief = report
        .failure("Open failed")
        .details("Missing file")
        .category_visible(false)
        .verbose(true);
    assert_eq!(
        brief.compact().to_string(),
        "ERROR [001] Open failed | Missing file"
    );

    let error = App::Input {
        source: Problem::Missing("Guide.md".into()).into(),
    };
    assert_eq!(error.code().to_string(), "CLI-001");
    assert_eq!(error.failure().as_deref(), Some("Cannot open Guide.md"));
    assert_eq!(
        error.diagnose().to_string(),
        "ERROR [CLI-001] Cannot open Guide.md"
    );
    assert_eq!(
        App::Config.diagnose().compact().to_string(),
        "ERROR [APP-002] | Invalid setting"
    );
}
