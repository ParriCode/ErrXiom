#[derive(errxiom::Diagnose)]
enum Invalid {
    #[diagnose(transparent)]
    #[code(1)]
    Inner(u8),
}
fn main() {}
