#[derive(errxiom::Diagnose)]
#[code(1)]
#[failure("Failed")]
enum Invalid {
    #[category("IO")]
    Missing {
        #[reason("Missing")]
        path: String,
    },
    Other(#[details("Details")] String),
}
fn main() {}
