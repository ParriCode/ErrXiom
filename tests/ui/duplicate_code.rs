#[derive(errxiom::Diagnose)]
#[category("DOC")]
enum Invalid {
    #[code(1)]
    First,
    #[code(1)]
    Second,
}
fn main() {}
