//! Build and format user guidance independently of the original error.

use super::errorcode::ErrorCode;
use super::result::{capture, take_diagnosis};
use std::borrow::Cow;
use std::error::Error;

/// Optional technical data shared by all output formats.
#[derive(Debug, Clone, Default)]
pub struct Technical {
    /// Technical message supplied by the application.
    pub details: Option<Box<str>>,
    /// Original type name and message captured by [`crate::ResultExt`].
    pub source: Option<crate::Source>,
}

/// A standalone diagnostic. Display skips absent fields.
/// See [`Diagnosis::verbose`] for detail visibility. Literal guidance messages
/// borrow static text. Interpolated messages own their formatted values,
/// so a diagnosis can outlive the error that produced it.
///
/// Use [`Diagnose::diagnose`] for typed errors or [`Diagnosis::default`]
/// to build a report manually with no code or messages.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Diagnosis {
    /// Optional category and numeric identifier for this failure.
    pub code: &'static ErrorCode,
    /// Action that failed.
    pub failure: Option<Cow<'static, str>>,
    /// Cause in plain language.
    pub reason: Option<Cow<'static, str>>,
    /// Suggested next step.
    pub solution: Option<Cow<'static, str>>,
    /// Allocated when details or a captured source are present.
    pub technical: Option<Box<Technical>>,
    /// Per-field overrides. Each diagnosis has its own settings.
    pub visibility: crate::Visibility,
}

impl Diagnosis {
    /// Set the failed action on this diagnosis without changing visibility.
    #[must_use]
    pub fn failure(mut self, message: impl Into<Cow<'static, str>>) -> Self {
        self.failure = Some(message.into());
        self
    }

    /// Set the cause on this diagnosis without changing visibility.
    #[must_use]
    pub fn reason(mut self, message: impl Into<Cow<'static, str>>) -> Self {
        self.reason = Some(message.into());
        self
    }

    /// Set the suggested next step on this diagnosis without changing visibility.
    #[must_use]
    pub fn solution(mut self, message: impl Into<Cow<'static, str>>) -> Self {
        self.solution = Some(message.into());
        self
    }

    /// Borrow technical text regardless of visibility.
    pub fn detail_text(&self) -> Option<&str> {
        self.technical.as_ref()?.details.as_deref()
    }

    /// Borrow the captured error snapshot regardless of visibility.
    pub fn captured_source(&self) -> Option<&crate::Source> {
        self.technical.as_ref()?.source.as_ref()
    }

    /// Set the technical details on this diagnosis without changing visibility.
    #[must_use]
    pub fn details(mut self, message: impl Into<String>) -> Self {
        self.technical.get_or_insert_default().details = Some(message.into().into_boxed_str());
        self
    }
}

/// Describe a typed error without consuming it or parsing its display text.
/// Implement this trait manually for dynamic details or derive it on an enum.
pub trait Diagnose: Error {
    /// Optional category and numeric identifier for this failure.
    fn code(&self) -> &'static ErrorCode {
        Default::default()
    }

    /// Cause in plain language.
    fn reason(&self) -> Option<Cow<'static, str>> {
        None
    }
    /// Suggested next step.
    fn solution(&self) -> Option<Cow<'static, str>> {
        None
    }
    /// Action that failed.
    fn failure(&self) -> Option<Cow<'static, str>> {
        None
    }

    /// Optional technical text. Only supply information safe to display.
    fn details(&self) -> Option<String> {
        None
    }

    /// Derives can skip formatting a replaced failure. Manual implementations
    /// retain their custom diagnosis and visibility by default.
    #[doc(hidden)]
    fn diagnose_with(&self, action: Option<Cow<'static, str>>) -> Diagnosis {
        let mut d = self.diagnose();
        if action.is_some() {
            d.failure = action;
        }
        d
    }

    /// Build a value the caller can customize before rendering. It borrows the
    /// error, so it captures no source. See [`Self::into_diagnosis`].
    fn diagnose(&self) -> Diagnosis {
        build(self, None)
    }

    /// Consume the error, also capturing its text and causes for verbose output.
    fn into_diagnosis(mut self) -> Diagnosis
    where
        Self: Sized + 'static,
    {
        take_diagnosis(&mut self).unwrap_or_else(|| {
            let mut diagnosis = self.diagnose();
            capture(&self, std::any::type_name::<Self>(), &mut diagnosis);
            diagnosis
        })
    }
}

/// Build a report from the accessors. An action replaces the failure without
/// evaluating it. Derived implementations call this too.
#[doc(hidden)]
pub fn build<E: Diagnose + ?Sized>(error: &E, action: Option<Cow<'static, str>>) -> Diagnosis {
    Diagnosis {
        code: error.code(),
        failure: action.or_else(|| error.failure()),
        reason: error.reason(),
        solution: error.solution(),
        technical: error.details().map(|message| {
            Box::new(Technical {
                details: Some(message.into_boxed_str()),
                source: None,
            })
        }),
        visibility: Default::default(),
    }
}

impl Error for Diagnosis {}

// A transparent wrapper may itself contain a completed diagnosis.
impl Diagnose for Diagnosis {
    fn code(&self) -> &'static ErrorCode {
        self.code
    }
    fn failure(&self) -> Option<Cow<'static, str>> {
        self.failure.clone()
    }
    fn reason(&self) -> Option<Cow<'static, str>> {
        self.reason.clone()
    }
    fn solution(&self) -> Option<Cow<'static, str>> {
        self.solution.clone()
    }
    fn details(&self) -> Option<String> {
        self.detail_text().map(str::to_owned)
    }
    fn diagnose(&self) -> Diagnosis {
        self.clone()
    }
}
