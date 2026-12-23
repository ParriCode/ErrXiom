//! One schema for every serializer. Select details before serialization.
use crate::Diagnosis;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename = "diagnosis")]
struct Record<'a> {
    code: Option<String>,
    category: Option<&'static str>,
    id: Option<u16>,
    failure: Option<&'a str>,
    reason: Option<&'a str>,
    solution: Option<&'a str>,
    details: Option<&'a str>,
    source_type: Option<&'static str>,
    source_message: Option<&'a str>,
}

impl Diagnosis {
    fn record(&self, verbose: bool) -> Record<'_> {
        let d = self.visible(verbose);
        Record {
            code: (!d.code.is_empty()).then(|| d.code.to_string()),
            category: d.code.category,
            id: d.code.id,
            failure: d.failure,
            reason: d.reason,
            solution: d.solution,
            details: d.details,
            source_type: d.source.map(|s| s.kind),
            source_message: d.source.map(|s| s.message.as_str()),
        }
    }
}

// Both entry points use the same schema and preserve the serializer's error type.
macro_rules! export {
    ($normal:ident,$verbose:ident,$format:literal,$error:ty,$encode:path) => {
        impl Diagnosis {
            #[doc=concat!("Encode as ",$format," using the configured detail visibility.\n\n# Errors\nReturns an error if encoding fails.")]
            pub fn $normal(&self)->Result<String,$error> { $encode(&self.record(false)) }
            #[doc=concat!("Encode as ",$format," requesting details unless explicitly disabled.\n\n# Errors\nReturns an error if encoding fails.")]
            pub fn $verbose(&self)->Result<String,$error> { $encode(&self.record(true)) }
        }
    };
}

#[cfg(feature = "json")]
export!(
    to_json,
    to_json_verbose,
    "JSON",
    serde_json::Error,
    serde_json::to_string
);
#[cfg(feature = "toml")]
export!(
    to_toml,
    to_toml_verbose,
    "TOML",
    toml::ser::Error,
    toml::to_string
);
#[cfg(feature = "toon")]
export!(
    to_toon,
    to_toon_verbose,
    "TOON",
    serde_toon::Error,
    serde_toon::to_string
);
#[cfg(feature = "xml")]
export!(to_xml, to_xml_verbose, "XML", quick_xml::se::SeError, xml);
#[cfg(feature = "csv")]
export!(
    to_csv,
    to_csv_verbose,
    "CSV with a header",
    csv::Error,
    csv_record
);

#[cfg(feature = "csv")]
fn csv_record(record: &Record<'_>) -> Result<String, csv::Error> {
    let mut bytes = Vec::new();
    {
        let mut writer = csv::Writer::from_writer(&mut bytes);
        writer.serialize(record)?;
        writer.flush()?;
    }
    Ok(String::from_utf8(bytes)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.utf8_error()))?)
}

#[cfg(feature = "xml")]
fn xml(record: &Record<'_>) -> Result<String, quick_xml::se::SeError> {
    // XML 1.0 cannot represent these characters even as numeric entities.
    for text in [
        record.category,
        record.failure,
        record.reason,
        record.solution,
        record.details,
        record.source_type,
        record.source_message,
    ]
    .into_iter()
    .flatten()
    {
        if text
            .chars()
            .any(|c| matches!(c,'\0'..='\x08'|'\x0b'|'\x0c'|'\x0e'..='\x1f'|'\u{fffe}'|'\u{ffff}'))
        {
            return Err(quick_xml::se::SeError::Custom(
                "Invalid XML 1.0 character".into(),
            ));
        }
    }
    quick_xml::se::to_string(record)
}
