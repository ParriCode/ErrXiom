#[derive(errxiom::Diagnose)]
enum Invalid {
    #[details("{value:?}")]
    Failed { value: u32 },
}
fn main() {}
