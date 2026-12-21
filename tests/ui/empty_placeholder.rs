#[derive(errxiom::Diagnose)]
enum Invalid {
    #[solution("Try {}")]
    Retry(String),
}
fn main() {}
