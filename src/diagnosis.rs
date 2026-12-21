//! Build and format user guidance while keeping the original error available.

use super::errorcode::ErrorCode;
use std::borrow::Cow;
use std::error::Error;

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
    pub code: ErrorCode,
    /// Action that failed.
    pub failure: Option<Cow<'static, str>>,
    /// Cause in plain language.
    pub reason: Option<Cow<'static, str>>,
    /// Suggested next step.
    pub solution: Option<Cow<'static, str>>,
    /// Optional technical text. Only supply information safe to display.
    pub details: Option<String>,
    /// Per-field overrides. The default inherits the process settings.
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

    /// Set the technical details on this diagnosis without changing visibility.
    #[must_use]
    pub fn details(mut self, message: impl Into<String>) -> Self {
        self.details = Some(message.into());
        self
    }
}

/// Describe a typed error without consuming it or parsing its display text.
/// Implement this trait manually for dynamic details or derive it on an enum.
pub trait Diagnose: Error {
    /// Optional category and numeric identifier for this failure.
    fn code(&self) -> ErrorCode {
        ErrorCode::default()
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

    /// Build a value the caller can customize before rendering.
    fn diagnose(&self) -> Diagnosis {
        Diagnosis {
            code: self.code(),
            failure: self.failure(),
            reason: self.reason(),
            solution: self.solution(),
            details: self.details(),
            visibility: Default::default(),
        }
    }
}
