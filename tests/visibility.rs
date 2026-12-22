//! Isolate global changes in a dedicated test process.
use errxiom::{Diagnose, configure};

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("DOC")]
enum Problem {
    #[error("bad input")]
    #[code(42)]
    #[failure("OpenFailed")]
    #[reason("FileMissing")]
    #[solution("CheckPath")]
    #[details("FileLookup")]
    Missing,
}

#[test]
fn visibility_is_resolved_per_field_at_render_time() {
    let d = Problem::Missing.diagnose();
    let default = "ERROR [DOC-042] OpenFailed | FileMissing | CheckPath";
    assert_eq!(d.compact().to_string(), default);
    configure().error_label_visible(false).apply();
    assert_eq!(
        d.compact().to_string(),
        "[DOC-042] OpenFailed | FileMissing | CheckPath"
    );
    assert_eq!(
        d.clone().error_label_visible(true).compact().to_string(),
        default
    );
    configure().error_label_visible(true).apply();
    let partial = d
        .clone()
        .category_visible(false)
        .reason_visible(true)
        .verbose(false);
    for mask in 0u8..64 {
        let on = |bit: u8| mask & (1u8 << bit) != 0;
        configure()
            .category_visible(on(0))
            .code_visible(on(1))
            .failure_visible(on(2))
            .reason_visible(on(3))
            .solution_visible(on(4))
            .verbose(on(5))
            .apply();
        let fields = [
            "DOC",
            "042",
            "OpenFailed",
            "FileMissing",
            "CheckPath",
            "FileLookup",
        ];
        let check = |text: String| {
            for (i, token) in fields.iter().enumerate() {
                assert_eq!(text.contains(token), on(i as u8), "{mask}: {text}");
            }
        };
        check(d.to_string());
        check(d.compact().to_string());
        #[cfg(feature = "color")]
        check(d.colored().to_string());
        #[cfg(feature = "json")]
        {
            let data: serde_json::Value = serde_json::from_str(&d.to_json().unwrap()).unwrap();
            let code = [None, Some("DOC"), Some("042"), Some("DOC-042")][(mask & 3) as usize];
            assert_eq!(data["code"], serde_json::json!(code));
            assert_eq!(data["id"], serde_json::json!(on(1).then_some(42)));
            assert_eq!(data["category"], serde_json::json!(on(0).then_some("DOC")));
            check(data.to_string());
        }
        #[cfg(feature = "csv")]
        check(d.to_csv().unwrap());
        #[cfg(feature = "toml")]
        check(d.to_toml().unwrap());
        #[cfg(feature = "xml")]
        check(d.to_xml().unwrap());
        #[cfg(feature = "toon")]
        check(d.to_toon().unwrap());

        let text = format!("{partial:#}");
        assert!(!text.contains("DOC") && !text.contains("FileLookup"));
        assert!(text.contains("FileMissing"));
        assert_eq!(text.contains("042"), on(1));
        assert_eq!(text.contains("OpenFailed"), on(2));
        assert_eq!(text.contains("CheckPath"), on(4));
    }
    configure().hide_all().apply();
    assert_eq!(d.to_string(), "ERROR");
    assert_eq!(
        d.clone().show_all().compact().to_string(),
        format!("{default} | FileLookup")
    );
    let pending = configure().failure_visible(true);
    configure().code_visible(true).apply();
    pending.apply();
    assert_eq!(d.to_string(), "ERROR [042] OpenFailed");
    configure().show_all().verbose(false).apply();
    assert_eq!(d.compact().to_string(), default);
    let minimal = d.hide_all().category_visible(true).solution_visible(true);
    assert_eq!(
        format!("{minimal:#}"),
        "ERROR [DOC]\n\n  Solution\n    CheckPath"
    );
    #[cfg(feature = "json")]
    assert_eq!(
        minimal.to_json().unwrap(),
        minimal.to_json_verbose().unwrap()
    );
}
