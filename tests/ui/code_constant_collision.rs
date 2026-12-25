#[allow(non_camel_case_types)]
#[derive(errxiom::Diagnose)]
enum Invalid {
    #[code(1)]
    HttpError,
    #[code(2)]
    HTTPError,
    #[code(3)]
    Missing,
    MISSING_CODE,
}
fn main() {}
