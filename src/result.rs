//! Turn failed operations into diagnostics without retaining the error object.
use crate::{Diagnose, Diagnosis};
use std::{any::type_name, borrow::Cow, error::Error, fmt::Write};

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

/// Original type name and text, including its causes. Both may contain private information.
#[derive(Debug, Clone)]
pub struct Source {
    /// Diagnostic type name, which may change between builds.
    pub kind: &'static str,
    /// Display text of the original error and its [`Error::source`] chain, joined
    /// with `: `. A cause that the text already ends with is not repeated, and
    /// only the first 32 are read. Captured once on failure.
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

// Limit the causes read, in case a faulty error returns itself as its source.
const MAX_CAUSES: usize = 32;

/// Join an error and its causes in one buffer, skipping text already included.
fn chain(error: &dyn Error) -> String {
    let mut message = error.to_string();
    let causes = std::iter::successors(error.source(), |&cause| cause.source());
    for cause in causes.take(MAX_CAUSES) {
        let end = message.len();
        // Writing to a String only fails if the cause's own Display fails.
        let written = write!(message, ": {cause}");
        let (previous, added) = message.split_at(end);
        if written.is_err() || includes(previous, &added[2..]) {
            message.truncate(end);
        }
    }
    message
}

/// Whether a message is its cause or ends with it after `: `, as many errors do.
/// Repeating a cause is better than losing it, so other matches don't count.
fn includes(message: &str, cause: &str) -> bool {
    cause.is_empty()
        || message
            .strip_suffix(cause)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with(": "))
}

// These helpers take `dyn Error` so each error type does not compile its own copy.
fn take_diagnosis(error: &mut (dyn Error + 'static)) -> Option<Diagnosis> {
    error.downcast_mut::<Diagnosis>().map(std::mem::take)
}

fn capture(error: &dyn Error, kind: &'static str, diagnosis: &mut Diagnosis) {
    diagnosis
        .technical
        .get_or_insert_default()
        .source
        .get_or_insert_with(|| Source {
            kind,
            message: chain(error),
        });
}

fn classify(
    error: &mut (dyn Error + 'static),
    kind: &'static str,
    mut diagnosis: Diagnosis,
) -> Diagnosis {
    if let Some(previous) = take_diagnosis(error) {
        diagnosis.visibility = previous.visibility;
        if let Some(data) = diagnosis.technical.as_mut() {
            data.source = previous.technical.and_then(|t| t.source);
        } else if let Some(mut data) = previous.technical.filter(|t| t.source.is_some()) {
            data.details = None;
            diagnosis.technical = Some(data);
        }
    } else {
        // An entry's own source gives way to the error that actually failed.
        if let Some(data) = diagnosis.technical.as_mut() {
            data.source = None;
        }
        capture(error, kind, &mut diagnosis);
    }
    diagnosis
}

fn add_context(
    error: &mut (dyn Error + 'static),
    kind: &'static str,
    action: Cow<'static, str>,
) -> Diagnosis {
    let mut diagnosis = take_diagnosis(error).unwrap_or_else(|| {
        let mut diagnosis = Diagnosis::default();
        capture(error, kind, &mut diagnosis);
        diagnosis
    });
    diagnosis.failure = Some(action);
    diagnosis
}

impl<T, E: Error + 'static> ResultExt<T, E> for std::result::Result<T, E> {
    fn diagnose(self) -> Result<T>
    where
        E: Diagnose,
    {
        self.map_err(|mut error| {
            take_diagnosis(&mut error).unwrap_or_else(|| {
                let mut diagnosis = error.diagnose();
                capture(&error, type_name::<E>(), &mut diagnosis);
                diagnosis
            })
        })
    }

    fn diagnose_as(self, entry: impl Diagnose) -> Result<T> {
        self.diagnose_by(|_| entry)
    }

    fn diagnose_by<D: Diagnose>(self, select: impl FnOnce(&E) -> D) -> Result<T> {
        self.map_err(|mut error| {
            let diagnosis = select(&error).diagnose();
            classify(&mut error, type_name::<E>(), diagnosis)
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
        self.map_err(|mut error| {
            let diagnosis = select(&error).diagnose_with(Some(action.into()));
            classify(&mut error, type_name::<E>(), diagnosis)
        })
    }

    fn context(self, action: impl Into<Cow<'static, str>>) -> Result<T> {
        self.map_err(|mut error| add_context(&mut error, type_name::<E>(), action.into()))
    }
}
