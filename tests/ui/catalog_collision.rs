#[allow(non_camel_case_types)]
#[derive(errxiom::Diagnose)]
#[category("IO")]
enum Invalid {
    #[code(1)]
    Missing,
    IO_001,
}
fn main() {}
