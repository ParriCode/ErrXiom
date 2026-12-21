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

fn main() {
    let report = Problem::Missing("Guide.md".into()).diagnose();
    assert_eq!(report.to_string(), "ERROR [CLI-001] Cannot open Guide.md");
}
