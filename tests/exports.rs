//! Check each optional serializer independently, including its absent-field policy.
#![cfg(any(
    feature = "json",
    feature = "toml",
    feature = "csv",
    feature = "toon",
    feature = "xml"
))]
use errxiom::{Diagnose, Diagnosis, ErrorCode, ResultExt};

const FAILURE: &str = "Open \"A, B\" & <Guía>";
#[cfg(any(feature = "json", feature = "csv", feature = "toml", feature = "toon"))]
const DETAIL: &str = "NotFound";

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("DOC")]
enum Document {
    #[code(9)]
    #[error("private_marker")]
    #[solution("Check the path.")]
    #[details("NotFound")]
    Missing,
}

fn sample() -> Diagnosis {
    Err::<(), _>(Document::Missing)
        .diagnose_as(Document::DOC_009)
        .context(FAILURE)
        .unwrap_err()
}

#[cfg(feature = "json")]
#[test]
fn json_preserves_types_and_uses_null_for_absence() {
    let d = sample();
    for (text, details) in [
        (d.to_json().unwrap(), None),
        (d.to_json_verbose().unwrap(), Some(DETAIL)),
    ] {
        let data: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            data,
            serde_json::json!({"code":"DOC-009","category":"DOC","id":9,"failure":FAILURE,"reason":null,"solution":"Check the path.","details":details,"source_type":details.map(|_| std::any::type_name::<Document>()),"source_message":details.map(|_| "private_marker")})
        );
    }
}

#[cfg(feature = "csv")]
#[test]
fn csv_quotes_embedded_commas_quotes_and_newlines() {
    let mut d = sample();
    d.solution = Some("First\nSecond".into());
    for (text, details) in [
        (d.to_csv().unwrap(), ""),
        (d.to_csv_verbose().unwrap(), DETAIL),
    ] {
        let mut reader = csv::Reader::from_reader(text.as_bytes());
        assert_eq!(
            reader.headers().unwrap().iter().collect::<Vec<_>>(),
            [
                "code",
                "category",
                "id",
                "failure",
                "reason",
                "solution",
                "details",
                "source_type",
                "source_message"
            ]
        );
        let mut records = reader.records();
        let row = records.next().unwrap().unwrap();
        assert_eq!(
            row.iter().collect::<Vec<_>>(),
            [
                "DOC-009",
                "DOC",
                "9",
                FAILURE,
                "",
                "First\nSecond",
                details,
                if details.is_empty() {
                    ""
                } else {
                    std::any::type_name::<Document>()
                },
                if details.is_empty() {
                    ""
                } else {
                    "private_marker"
                }
            ]
        );
        assert!(records.next().is_none());
    }
}

#[cfg(feature = "toml")]
#[test]
fn toml_omits_absent_fields() {
    let d = sample();
    for (text, details) in [
        (d.to_toml().unwrap(), None),
        (d.to_toml_verbose().unwrap(), Some(DETAIL)),
    ] {
        let data: toml::Table = toml::from_str(&text).unwrap();
        assert_eq!(data["failure"].as_str(), Some(FAILURE));
        assert_eq!(data["id"].as_integer(), Some(9));
        assert!(!data.contains_key("reason"));
        assert_eq!(data.get("details").and_then(toml::Value::as_str), details);
    }
}

#[cfg(feature = "toon")]
#[test]
fn toon_round_trips_interpolated_text_and_optional_fields() {
    #[derive(serde::Deserialize)]
    struct Record {
        code: String,
        failure: String,
        reason: Option<String>,
        details: Option<String>,
    }
    let d = sample();
    for (text, details) in [
        (d.to_toon().unwrap(), None),
        (d.to_toon_verbose().unwrap(), Some(DETAIL)),
    ] {
        let record: Record = serde_toon::from_str(&text).unwrap();
        assert_eq!(record.code, "DOC-009");
        assert_eq!(record.failure, FAILURE);
        assert!(record.reason.is_none());
        assert_eq!(record.details.as_deref(), details);
    }
}

#[cfg(feature = "xml")]
#[test]
fn xml_escapes_markup_and_leaves_absent_elements_empty() {
    let d = sample();
    for (text, details) in [
        (d.to_xml().unwrap(), "<details/>"),
        (d.to_xml_verbose().unwrap(), "<details>NotFound</details>"),
    ] {
        assert!(text.starts_with("<diagnosis><code>DOC-009</code>"));
        assert!(text.contains("&amp; &lt;Guía&gt;"));
        assert!(text.contains("<reason/>"));
        assert!(text.contains(details));
        assert_eq!(text.contains("private_marker"), details != "<details/>");
    }
}

#[cfg(feature = "xml")]
#[test]
fn xml_checks_only_fields_selected_for_output() {
    let mut d = sample();
    d = d.details("invalid\0detail");
    assert!(d.to_xml().is_ok());
    assert!(d.to_xml_verbose().is_err());
    d.failure = Some("invalid\0failure".into());
    assert!(d.to_xml().is_err());
}

#[cfg(feature = "json")]
#[test]
fn json_preserves_partial_and_absent_identifiers() {
    let mut d = sample();
    for (identity, code) in [
        (
            &ErrorCode {
                category: Some("DOC"),
                id: None,
            },
            Some("DOC"),
        ),
        (
            &ErrorCode {
                category: None,
                id: Some(0),
            },
            Some("000"),
        ),
        (Default::default(), None),
    ] {
        d.code = identity;
        let ErrorCode { category, id } = identity;
        let record: serde_json::Value = serde_json::from_str(&d.to_json().unwrap()).unwrap();
        for (key, value) in [
            ("category", serde_json::json!(category)),
            ("id", serde_json::json!(id)),
            ("code", serde_json::json!(code)),
        ] {
            assert_eq!(record.get(key), Some(&value));
        }
    }
}

#[test]
#[cfg(any(feature = "toon", feature = "csv", feature = "toml", feature = "xml"))]
fn absent_identifiers_follow_each_formats_missing_value_policy() {
    let mut d = sample();
    for identity in [
        Default::default(),
        &ErrorCode {
            category: None,
            id: Some(0),
        },
    ] {
        d.code = identity;
        let id = identity.id;
        let code = id.map(|_| "000");
        #[cfg(feature = "toml")]
        {
            let table: toml::Table = toml::from_str(&d.to_toml().unwrap()).unwrap();
            assert_eq!(table.get("code").and_then(toml::Value::as_str), code);
            assert_eq!(
                table.get("id").and_then(toml::Value::as_integer),
                id.map(i64::from)
            );
            assert!(!table.contains_key("category"));
        }
        #[cfg(feature = "csv")]
        {
            let text = d.to_csv().unwrap();
            let row = csv::Reader::from_reader(text.as_bytes())
                .records()
                .next()
                .unwrap()
                .unwrap();
            assert_eq!(&row[0], code.unwrap_or_default());
            assert_eq!(&row[1], "");
            assert_eq!(&row[2], id.map(|n| n.to_string()).unwrap_or_default());
        }
        #[cfg(feature = "xml")]
        {
            let expected = match code {
                Some(_) => "<code>000</code><category/><id>0</id>",
                None => "<code/><category/><id/>",
            };
            assert!(d.to_xml().unwrap().contains(expected));
        }
        #[cfg(feature = "toon")]
        {
            #[derive(serde::Deserialize)]
            struct Fields {
                code: Option<String>,
                category: Option<String>,
                id: Option<u16>,
            }
            let fields: Fields = serde_toon::from_str(&d.to_toon().unwrap()).unwrap();
            assert_eq!(
                (fields.code.as_deref(), fields.category, fields.id),
                (code, None, id)
            );
        }
    }
}
