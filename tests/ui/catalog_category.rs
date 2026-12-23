#[derive(errxiom::Diagnose)]
#[category("FILE-IO")]
enum Invalid {
    #[code(1)]
    Missing,
}
fn main() {}
