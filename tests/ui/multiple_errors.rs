#[derive(errxiom::Diagnose)]
enum Invalid {
    #[code(1)]
    #[failure("Missing {path}")]
    #[reason(" ")]
    First,
    #[code(1)]
    Second,
    #[diagnose(transparent)]
    Third,
}

fn main() {}
