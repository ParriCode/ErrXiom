#[derive(errxiom::Diagnose)]
enum Invalid {
    #[reason("{1}")]
    Failed(u32),
}
fn main() {}
