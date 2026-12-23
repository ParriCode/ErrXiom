//! Compile with the local runtime under its downstream dependency name.
use diagnostics::{Diagnose, ResultExt, lfmt};

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("CLI")]
enum Problem {
    #[code(1)]
    #[error("invalid input")]
    #[reason("A number was expected.")]
    Invalid,
}

fn parse() -> diagnostics::Result<u16> {
    let field = "port";
    "bad"
        .parse()
        .context_as(Problem::CLI_001, lfmt!("Could not read the {field}"))
}

fn main() {
    let d = parse().unwrap_err();
    assert_eq!(d.code.to_string(), "CLI-001");
    assert_eq!(d.failure.as_deref(), Some("Could not read the port"));
    assert_eq!(d.reason, Problem::Invalid.reason());
}
