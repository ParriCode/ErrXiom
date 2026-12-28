//! One schema for every serializer. Select details before serialization.
use crate::Diagnosis;
use serde::Serialize;

/// A borrowed, serializable view of the fields selected for output.
///
/// Build it with [`Diagnosis::public_view`] or [`Diagnosis::verbose_view`] and
/// pass it to any Serde serializer. It uses the same schema as `to_json`.
/// Absent fields serialize as `None`. The view does not check that text is valid
/// for the target format.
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

#[cfg(feature = "json")]
impl Diagnosis {
    /// Encode as JSON using the configured detail visibility.
    ///
    /// # Errors
    /// Returns an error if encoding fails.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.record(false))
    }

    /// Encode as JSON requesting details unless explicitly disabled.
    ///
    /// # Errors
    /// Returns an error if encoding fails.
    pub fn to_json_verbose(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.record(true))
    }
}
