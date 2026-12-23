//! Verify local detail policy across terminal and machine output.
use errxiom::{Diagnose, Diagnosis, ResultExt};

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("INPUT")]
enum Problem {
    #[code(1)]
    #[error("bad input")]
    #[details("offset 42")]
    Invalid,
    #[error("missing")]
    Missing,
}

fn check(d: &Diagnosis, normal: bool, requested: bool) {
    let verify = |text: String, expected| {
        assert_eq!(text.contains("offset 42"), expected, "{text}");
        assert_eq!(text.contains("bad input"), expected, "{text}");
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
fn explicit_visibility_is_local_and_overrides_format_requests() {
    let error = Err::<(), _>(Problem::Invalid)
        .diagnose_as(Problem::INPUT_001)
        .context("Read failed")
        .unwrap_err();
    let hidden = error.clone().verbose(false);
    let shown = error.clone().verbose(true);
    assert_eq!(hidden.detail_text(), Some("offset 42"));
    check(&hidden, false, false);
    check(&shown, true, true);
    check(&error, false, true);
    let missing = Problem::Missing
        .diagnose()
        .category_visible(false)
        .verbose(true);
    assert_eq!(missing.detail_text(), None);
    assert_eq!(format!("{missing:#}"), "ERROR");
    assert_eq!(missing.compact().to_string(), "ERROR");
}

#[test]
fn reclassification_preserves_source_suppression() {
    let hidden = Err::<(), _>(Problem::Invalid)
        .context("Failed")
        .unwrap_err()
        .source_visible(false);
    let d = Err::<(), _>(hidden)
        .diagnose_as(Problem::INPUT_001)
        .unwrap_err();
    assert!(format!("{d:#}").contains("offset 42"));
    assert!(!format!("{d:#}").contains("bad input"));
    assert_eq!(d.captured_source().unwrap().message, "bad input");
}
