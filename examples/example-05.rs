//! One verbosity decision controls terminal output and every export.
//! Run with `cargo run --all-features --example example-05 -- -v`.
pub mod support;
use errxiom::ResultExt;
use support::{MathError, divide};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let verbose = std::env::args_os()
        .skip(1)
        .any(|arg| arg == "-v" || arg == "--verbose");
    let error = divide(10, 0)
        .context_as(MathError::MATH_001, "Could not calculate the average")
        .expect_err("the example deliberately uses a zero divisor");
    let diagnosis = error.verbose(verbose);
    println!("{diagnosis}");
    println!("{}", diagnosis.compact());
    #[cfg(feature = "color")]
    println!("{}", diagnosis.colored());
    #[cfg(feature = "json")]
    println!("{}", diagnosis.to_json()?);
    #[cfg(feature = "csv")]
    println!("{}", diagnosis.to_csv()?);
    #[cfg(feature = "toml")]
    println!("{}", diagnosis.to_toml()?);
    #[cfg(feature = "toon")]
    println!("{}", diagnosis.to_toon()?);
    #[cfg(feature = "xml")]
    println!("{}", diagnosis.to_xml()?);
    Ok(())
}
