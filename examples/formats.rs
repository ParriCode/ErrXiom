//! Run with cargo run --example formats --all-features. Add -- -v for details.
use errxiom::{Diagnosis, ErrorCode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let verbose = std::env::args_os()
        .skip(1)
        .any(|arg| arg == "-v" || arg == "--verbose");
    let mut diagnosis = Diagnosis::default()
        .failure("Could not register repository 'backend'")
        .reason("The directory does not exist.")
        .solution("Check the path, then try again.")
        .details("Filesystem error kind: NotFound");
    diagnosis.code = ErrorCode {
        category: Some("GIT"),
        id: Some(1),
    };
    macro_rules! display {
        ($name:literal,$view:expr) => {
            println!("\n{}", $name);
            if verbose {
                println!("{:#}", $view);
            } else {
                println!("{}", $view);
            }
        };
    }
    display!("Plain", diagnosis);
    display!("Compact", diagnosis.compact());
    #[cfg(feature = "color")]
    display!("Colored", diagnosis.colored());

    macro_rules! show {
        ($feature:literal,$normal:ident,$verbose:ident) => {
            #[cfg(feature=$feature)]
            {
                let text = if verbose {
                    diagnosis.$verbose()?
                } else {
                    diagnosis.$normal()?
                };
                println!("\n{}\n{}", $feature.to_uppercase(), text.trim_end());
            }
        };
    }
    show!("json", to_json, to_json_verbose);
    show!("csv", to_csv, to_csv_verbose);
    show!("toml", to_toml, to_toml_verbose);
    show!("toon", to_toon, to_toon_verbose);
    show!("xml", to_xml, to_xml_verbose);
    Ok(())
}
