#[derive(errxiom::Diagnose)]
enum Invalid {
    #[diagnose(transparent)]
    #[reason("Other {missing}")]
    Inner(u8),
}
fn main() {}
