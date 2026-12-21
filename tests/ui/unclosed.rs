#[derive(errxiom::Diagnose)]
#[category("DOC")]
enum Invalid {
    #[code(1)]
    #[solution("Check {path")]
    Missing { path: String },
}
fn main() {}
