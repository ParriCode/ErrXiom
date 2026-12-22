#[derive(errxiom::Diagnose)]
enum Invalid {
    #[diagnose(transparent)]
    Empty,
}
fn main() {}
