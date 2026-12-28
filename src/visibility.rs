//! Field selection shared by text renderers and structured exports.
use crate::{Diagnosis, ErrorCode};

/// Per-diagnosis visibility. Technical details are hidden by default.
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Visibility {
    error_label: bool,
    category: bool,
    code: bool,
    failure: bool,
    reason: bool,
    solution: bool,
    /// `None` follows the request of each output. An explicit choice wins over it.
    details: Option<bool>,
    source: Option<bool>,
}

impl Default for Visibility {
    fn default() -> Self {
        Self {
            error_label: true,
            category: true,
            code: true,
            failure: true,
            reason: true,
            solution: true,
            details: None,
            source: None,
        }
    }
}

macro_rules! field {
    ($name:ident, [$($field:ident),+], $doc:literal) => {
        impl Visibility {
            #[doc = $doc]
            pub fn $name(mut self, show: bool) -> Self {
                $(self.$field = show.into();)+
                self
            }
        }
        impl Diagnosis {
            #[doc = $doc]
            #[must_use]
            pub fn $name(mut self, show: bool) -> Self {
                self.visibility = self.visibility.$name(show);
                self
            }
        }
    };
}

field!(
    category_visible,
    [category],
    "Show or hide the category prefix."
);
field!(
    code_visible,
    [code],
    "Show or hide the numeric ID independently of the category."
);
field!(
    failure_visible,
    [failure],
    "Show or hide the failed action."
);
field!(reason_visible, [reason], "Show or hide the reason.");
field!(
    solution_visible,
    [solution],
    "Show or hide the suggested solution."
);
field!(
    error_label_visible,
    [error_label],
    "Show or hide the ERROR prefix in text output. Independent of show_all and hide_all."
);
field!(
    verbose,
    [details, source],
    "Show or hide technical details and the captured source."
);
field!(
    source_visible,
    [source],
    "Show or hide the captured source independently."
);

impl Visibility {
    /// Select every field, including technical details.
    pub fn show_all(self) -> Self {
        self.all(true)
    }

    /// Hide every field. Leave the ERROR label setting unchanged.
    pub fn hide_all(self) -> Self {
        self.all(false)
    }

    fn all(self, show: bool) -> Self {
        Self {
            error_label: self.error_label,
            category: show,
            code: show,
            failure: show,
            reason: show,
            solution: show,
            details: Some(show),
            source: Some(show),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Visible<'a> {
    pub source: Option<&'a crate::Source>,
    pub error_label: bool,
    pub code: ErrorCode,
    pub failure: Option<&'a str>,
    pub reason: Option<&'a str>,
    pub solution: Option<&'a str>,
    pub details: Option<&'a str>,
}

impl Diagnosis {
    /// Show all supplied fields for this diagnosis.
    #[must_use]
    pub fn show_all(mut self) -> Self {
        self.visibility = self.visibility.show_all();
        self
    }

    /// Hide every field for this diagnosis. Leave the ERROR label setting unchanged.
    #[must_use]
    pub fn hide_all(mut self) -> Self {
        self.visibility = self.visibility.hide_all();
        self
    }

    pub(crate) fn visible(&self, requested: bool) -> Visible<'_> {
        let show = self.visibility;
        Visible {
            source: self
                .captured_source()
                .filter(|_| show.source.unwrap_or(requested)),
            error_label: show.error_label,
            code: ErrorCode {
                category: self.code.category.filter(|_| show.category),
                id: self.code.id.filter(|_| show.code),
            },
            failure: self.failure.as_deref().filter(|_| show.failure),
            reason: self.reason.as_deref().filter(|_| show.reason),
            solution: self.solution.as_deref().filter(|_| show.solution),
            details: self
                .detail_text()
                .filter(|_| show.details.unwrap_or(requested)),
        }
    }
}
