#[derive(errxiom::Diagnose)]
#[category("DOC")]
enum Invalid {
    #[code(1)]
    #[failure("Missing {path}")]
    Missing { name: String },
}
fn main() {}
