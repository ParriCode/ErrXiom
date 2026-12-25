//! One schema for every serializer. Select details before serialization.
use crate::Diagnosis;
use serde::Serialize;

/// A borrowed, serializable view of the fields selected for output.
///
/// Build it with [`Diagnosis::public_view`] or [`Diagnosis::verbose_view`] and
/// pass it to any Serde serializer. It uses the same schema as the `to_*` exports.
/// Absent fields serialize as `None`.
///
/// The view does not check that text is valid for the target format. XML 1.0
/// rejects some control characters, which `Diagnosis::to_xml` detects.
#[derive(Debug, Clone, Serialize)]
#[serde(rename = "diagnosis")]
#[must_use]
pub struct DiagnosisView<'a> {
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
    /// Borrow a serializable view that never includes details or the captured source,
    /// even after [`Diagnosis::verbose`] or [`Diagnosis::show_all`]. Other fields
    /// follow their visibility settings.
    ///
    /// Failure, reason and solution are not sanitized. Only interpolate values
    /// that are safe to show.
    ///
    /// ```
    /// let report = errxiom::Diagnosis::default()
    ///     .failure("Could not load the note")
    ///     .details("private path")
    ///     .verbose(true);
    /// let body = serde_json::to_value(report.public_view())?;
    /// assert_eq!(body["failure"], "Could not load the note");
    /// assert!(body["details"].is_null());
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn public_view(&self) -> DiagnosisView<'_> {
        DiagnosisView {
            details: None,
            source_type: None,
            source_message: None,
            ..self.record(false)
        }
    }

    /// Borrow a serializable view requesting details and source unless explicitly
    /// disabled. It can expose private data, so keep it for trusted consumers.
    pub fn verbose_view(&self) -> DiagnosisView<'_> {
        self.record(true)
    }

    fn record(&self, verbose: bool) -> DiagnosisView<'_> {
        let d = self.visible(verbose);
        DiagnosisView {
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
#[cfg(any(
    feature = "json",
    feature = "csv",
    feature = "toml",
    feature = "toon",
    feature = "xml"
))]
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
fn csv_record(record: &DiagnosisView<'_>) -> Result<String, csv::Error> {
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
fn xml(record: &DiagnosisView<'_>) -> Result<String, quick_xml::se::SeError> {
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
