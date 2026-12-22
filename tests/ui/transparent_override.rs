#[derive(errxiom::Diagnose)]
enum Invalid {
    #[diagnose(transparent)]
    #[reason("Other")]
    Inner(u8),
}
fn main() {}
