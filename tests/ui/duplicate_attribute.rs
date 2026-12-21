#[derive(errxiom::Diagnose)]
#[category("DOC")]
enum Invalid {
    #[code(1)]
    #[reason("A")]
    #[reason("B")]
    Missing,
}
fn main() {}
