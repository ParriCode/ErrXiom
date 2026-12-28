//! One schema for every serializer. Select details before serialization.
use crate::{Diagnosis, ErrorCode, visibility::Visible};
use serde::ser::{Serialize, SerializeStruct, Serializer};

/// A borrowed, serializable view of the fields selected for output.
///
/// Build it with [`Diagnosis::public_view`] or [`Diagnosis::verbose_view`] and
/// pass it to any Serde serializer. It uses the same schema as `to_json`.
/// Absent fields serialize as `None`. The view does not check that text is valid
/// for the target format.
#[derive(Debug, Clone)]
#[must_use]
pub struct DiagnosisView<'a>(Visible<'a>);

/// Writes the code straight into the output instead of allocating it first.
struct CodeText<'a>(&'a ErrorCode);

impl Serialize for CodeText<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self.0)
    }
}

// Written by hand so the `serde` feature doesn't need Serde's derive macro.
impl Serialize for DiagnosisView<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let d = &self.0;
        let code = (!d.code.is_empty()).then_some(CodeText(&d.code));
        let mut view = serializer.serialize_struct("diagnosis", 9)?;
        view.serialize_field("code", &code)?;
        view.serialize_field("category", &d.code.category)?;
        view.serialize_field("id", &d.code.id)?;
        view.serialize_field("failure", &d.failure)?;
        view.serialize_field("reason", &d.reason)?;
        view.serialize_field("solution", &d.solution)?;
        view.serialize_field("details", &d.details)?;
        view.serialize_field("source_type", &d.source.map(|s| s.kind))?;
        view.serialize_field("source_message", &d.source.map(|s| &s.message))?;
        view.end()
    }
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
        DiagnosisView(Visible {
            details: None,
            source: None,
            ..self.visible(false)
        })
    }

    /// Borrow a serializable view requesting details and source unless explicitly
    /// disabled. It can expose private data, so keep it for trusted consumers.
    pub fn verbose_view(&self) -> DiagnosisView<'_> {
        DiagnosisView(self.visible(true))
    }
}

#[cfg(feature = "json")]
impl Diagnosis {
    /// Encode as JSON using the configured detail visibility.
    ///
    /// # Errors
    /// Returns an error if encoding fails.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&DiagnosisView(self.visible(false)))
    }

    /// Encode as JSON requesting details unless explicitly disabled.
    ///
    /// # Errors
    /// Returns an error if encoding fails.
    pub fn to_json_verbose(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.verbose_view())
    }
}
