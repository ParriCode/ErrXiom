#[derive(errxiom::Diagnose)]
#[category("DOC")]
enum Invalid {
    #[code(1)]
    #[reason("Unexpected }")]
    Missing,
}
fn main() {}
