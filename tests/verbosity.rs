//! Keep process-wide setting changes isolated in a single integration test.
use errxiom::{Diagnose, Diagnosis, configure, is_verbose};

#[derive(Debug, thiserror::Error, Diagnose)]
enum Problem {
    #[error("bad input")]
    #[details("offset {offset}")]
    Invalid { offset: usize },
    #[error("missing")]
    Missing,
}

fn check(d: &Diagnosis, normal: bool, requested: bool) {
    let verify = |text: String, expected| {
        assert_eq!(text.contains("offset 42"), expected, "{text}");
    };
    verify(d.to_string(), normal);
    verify(format!("{d:#}"), requested);
    verify(d.compact().to_string(), normal);
    verify(format!("{:#}", d.compact()), requested);
    #[cfg(feature = "color")]
    {
        verify(d.colored().to_string(), normal);
        verify(format!("{:#}", d.colored()), requested);
    }
    macro_rules! export {
        ($feature:literal, $default:ident, $explicit:ident) => {
            #[cfg(feature = $feature)]
            {
                verify(d.$default().unwrap(), normal);
                verify(d.$explicit().unwrap(), requested);
            }
        };
    }
    export!("json", to_json, to_json_verbose);
    export!("toml", to_toml, to_toml_verbose);
    export!("xml", to_xml, to_xml_verbose);
    export!("csv", to_csv, to_csv_verbose);
    export!("toon", to_toon, to_toon_verbose);
}

#[test]
fn instance_overrides_explicit_format_and_global_default() {
    assert!(!is_verbose());
    let inherited = Problem::Invalid { offset: 42 }.diagnose();
    let hidden = inherited.clone().verbose(false);
    let shown = inherited.clone().verbose(true);
    let missing = Problem::Missing.diagnose().verbose(true);
    assert_eq!(missing.details, None);
    assert_eq!(hidden.details.as_deref(), Some("offset 42"));
    for global in [false, true, false] {
        configure().verbose(global).apply();
        assert_eq!(is_verbose(), global);
        check(&inherited, global, true);
        check(&hidden, false, false);
        check(&shown, true, true);
        assert_eq!(format!("{missing:#}"), "ERROR");
        assert_eq!(missing.compact().to_string(), "ERROR");
    }
}
