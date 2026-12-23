//! Turn failed operations into diagnostics without retaining the error object.
use crate::{Diagnose, Diagnosis};
use std::{borrow::Cow, error::Error};

/// An operation whose failure is ready to render.
pub type Result<T> = std::result::Result<T, Diagnosis>;

/// Defer formatting and argument evaluation until the operation fails.
///
/// ```
/// use errxiom::{ResultExt, lfmt};
/// let name = "port";
/// let result = "bad".parse::<u16>().context(lfmt!("Invalid {name}"));
/// assert_eq!(result.unwrap_err().failure.as_deref(), Some("Invalid port"));
/// ```
#[macro_export]
macro_rules! lfmt {
    ($($arg:tt)*) => {
        $crate::LazyFormat(|| ::std::format!($($arg)*))
    };
}

#[doc(hidden)]
pub struct LazyFormat<F>(pub F);

impl<F: FnOnce() -> String> From<LazyFormat<F>> for Cow<'static, str> {
    fn from(message: LazyFormat<F>) -> Self {
        Cow::Owned((message.0)())
    }
}

/// Original type name and Display text. Both may contain private information.
#[derive(Debug, Clone)]
pub struct Source {
    /// Diagnostic type name, which may change between builds.
    pub kind: &'static str,
    /// Original error text, captured once on failure.
    pub message: String,
}

/// Convert a failed operation, capturing its source for verbose output.
pub trait ResultExt<T, E> {
    /// Use the error's own guidance.
    fn diagnose(self) -> Result<T>
    where
        E: Diagnose;

    /// Select guidance from another error or catalog constant.
    fn diagnose_as(self, entry: impl Diagnose) -> Result<T>;

    /// Select guidance once on failure. The selector borrows the original
    /// error so its type and message remain available for source capture.
    fn diagnose_by<D: Diagnose>(self, select: impl FnOnce(&E) -> D) -> Result<T>;

    /// Select guidance and replace the action before formatting the default failure.
    fn context_as(self, entry: impl Diagnose, action: impl Into<Cow<'static, str>>) -> Result<T>;

    /// Select guidance on failure and replace its action. Use [`crate::lfmt!`]
    /// to defer formatting. Derived entries skip their default failure template.
    fn context_by<D: Diagnose>(
        self,
        select: impl FnOnce(&E) -> D,
        action: impl Into<Cow<'static, str>>,
    ) -> Result<T>;

    /// Set the failed action, keeping any existing diagnosis.
    /// All context methods accept literals, owned strings and [`crate::lfmt!`].
    fn context(self, action: impl Into<Cow<'static, str>>) -> Result<T>;
}

fn take_diagnosis(error: &mut (dyn Error + 'static)) -> Option<Diagnosis> {
    error.downcast_mut::<Diagnosis>().map(std::mem::take)
}

impl Source {
    fn capture<E: Error>(error: &E) -> Self {
        Self {
            kind: std::any::type_name::<E>(),
            message: error.to_string(),
        }
    }
}

fn classify<E: Error + 'static>(mut error: E, mut diagnosis: Diagnosis) -> Diagnosis {
    if let Some(previous) = take_diagnosis(&mut error) {
        diagnosis.visibility = previous.visibility;
        if let Some(data) = diagnosis.technical.as_mut() {
            data.source = previous.technical.and_then(|t| t.source);
        } else if let Some(mut data) = previous.technical.filter(|t| t.source.is_some()) {
            data.details = None;
            diagnosis.technical = Some(data);
        }
    } else {
        diagnosis.technical.get_or_insert_default().source = Some(Source::capture(&error));
    }
    diagnosis
}

impl<T, E: Error + 'static> ResultExt<T, E> for std::result::Result<T, E> {
    fn diagnose(self) -> Result<T>
    where
        E: Diagnose,
    {
        self.map_err(|mut error| {
            take_diagnosis(&mut error).unwrap_or_else(|| {
                let mut d = error.diagnose();
                d.technical
                    .get_or_insert_default()
                    .source
                    .get_or_insert_with(|| Source::capture(&error));
                d
            })
        })
    }

    fn diagnose_as(self, entry: impl Diagnose) -> Result<T> {
        self.diagnose_by(|_| entry)
    }

    fn diagnose_by<D: Diagnose>(self, select: impl FnOnce(&E) -> D) -> Result<T> {
        self.map_err(|error| {
            let diagnosis = select(&error).diagnose();
            classify(error, diagnosis)
        })
    }

    fn context_as(self, entry: impl Diagnose, action: impl Into<Cow<'static, str>>) -> Result<T> {
        self.context_by(|_| entry, action)
    }

    fn context_by<D: Diagnose>(
        self,
        select: impl FnOnce(&E) -> D,
        action: impl Into<Cow<'static, str>>,
    ) -> Result<T> {
        self.map_err(|error| {
            let diagnosis = select(&error).diagnose_with(Some(action.into()));
            classify(error, diagnosis)
        })
    }

    fn context(self, action: impl Into<Cow<'static, str>>) -> Result<T> {
        self.map_err(|mut error| {
            let d = take_diagnosis(&mut error).unwrap_or_else(|| Diagnosis {
                technical: Some(Box::new(crate::Technical {
                    source: Some(Source::capture(&error)),
                    details: None,
                })),
                ..Default::default()
            });
            d.failure(action)
        })
    }
}
