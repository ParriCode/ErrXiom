#[derive(errxiom::Diagnose)]
enum Invalid {
    #[diagnose(transparent)]
    Pair(u8, u8),
}
fn main() {}
