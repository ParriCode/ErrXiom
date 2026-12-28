//! Visibility belongs to one diagnosis, including all exported views.
use errxiom::{Diagnose, ResultExt};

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
    let d = Err::<(), _>(Problem::Missing)
        .diagnose_as(Problem::Missing)
        .context("OpenFailed")
        .unwrap_err();
    let default = "ERROR [DOC-042] OpenFailed | FileMissing | CheckPath";
    assert_eq!(d.compact().to_string(), default);
    let unlabeled = d.clone().error_label_visible(false);
    assert_eq!(
        unlabeled.compact().to_string(),
        "[DOC-042] OpenFailed | FileMissing | CheckPath"
    );
    assert_eq!(
        d.clone().error_label_visible(true).compact().to_string(),
        default
    );
    for mask in 0u8..128 {
        let on = |bit: u8| mask & (1u8 << bit) != 0;
        let d = d
            .clone()
            .category_visible(on(0))
            .code_visible(on(1))
            .failure_visible(on(2))
            .reason_visible(on(3))
            .solution_visible(on(4))
            .verbose(on(5))
            .source_visible(on(6));
        let fields = [
            "DOC",
            "042",
            "OpenFailed",
            "FileMissing",
            "CheckPath",
            "FileLookup",
            "bad input",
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

        let partial = d
            .category_visible(false)
            .reason_visible(true)
            .verbose(false);
        let text = format!("{partial:#}");
        assert!(!text.contains("DOC") && !text.contains("FileLookup"));
        assert!(text.contains("FileMissing"));
        assert_eq!(text.contains("042"), on(1));
        assert_eq!(text.contains("OpenFailed"), on(2));
        assert_eq!(text.contains("CheckPath"), on(4));
    }
    let hidden = d.clone().hide_all();
    assert_eq!(hidden.to_string(), "ERROR");
    assert_eq!(
        hidden.clone().show_all().compact().to_string(),
        format!(
            "{default} | FileLookup | {}: bad input",
            std::any::type_name::<Problem>()
        )
    );
    assert_eq!(
        hidden.failure_visible(true).code_visible(true).to_string(),
        "ERROR [042] OpenFailed"
    );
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

#[cfg(target_pointer_width = "64")]
#[test]
fn a_diagnosis_stays_small() {
    // Every fallible function returns this much. Grow it only on purpose.
    // The layout is up to the compiler, so allow it to shrink.
    assert!(size_of::<errxiom::Diagnosis>() <= 96);
    assert!(size_of::<errxiom::Result<u32>>() <= 96);
}
