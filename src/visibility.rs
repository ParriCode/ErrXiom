//! Field selection shared by text renderers and structured exports.
use crate::{Diagnosis, ErrorCode};

const CATEGORY: u16 = 1 << 0;
const CODE: u16 = 1 << 1;
const FAILURE: u16 = 1 << 2;
const REASON: u16 = 1 << 3;
const SOLUTION: u16 = 1 << 4;
const DETAILS: u16 = 1 << 5;
const ERROR_LABEL: u16 = 1 << 6;
const DEFAULTS: u16 = CATEGORY | CODE | FAILURE | REASON | SOLUTION;
const SOURCE: u16 = 1 << 8;
const SOURCE_SET: u16 = 1 << 9;
const VERBOSE: u16 = DETAILS | SOURCE;
const ALL_FIELDS: u16 = DEFAULTS | VERBOSE;
const DETAILS_SET: u16 = 1 << 7;

/// Per-diagnosis visibility. Technical details are hidden by default.
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Visibility(u16);

impl Default for Visibility {
    fn default() -> Self {
        Self(DEFAULTS | ERROR_LABEL)
    }
}

impl Visibility {
    fn set(&mut self, bits: u16, show: bool) {
        if bits & DETAILS != 0 {
            self.0 |= DETAILS_SET;
        }
        if bits & SOURCE != 0 {
            self.0 |= SOURCE_SET;
        }
        if show {
            self.0 |= bits;
        } else {
            self.0 &= !bits;
        }
    }
}

macro_rules! field {
    ($name:ident, $bits:ident, $doc:literal) => {
        impl Visibility {
            #[doc = $doc]
            pub fn $name(mut self, show: bool) -> Self {
                self.set($bits, show);
                self
            }
        }
        impl Diagnosis {
            #[doc = $doc]
            #[must_use]
            pub fn $name(mut self, show: bool) -> Self {
                self.visibility.set($bits, show);
                self
            }
        }
    };
}

field!(
    category_visible,
    CATEGORY,
    "Show or hide the category prefix."
);
field!(
    code_visible,
    CODE,
    "Show or hide the numeric ID independently of the category."
);
field!(failure_visible, FAILURE, "Show or hide the failed action.");
field!(reason_visible, REASON, "Show or hide the reason.");
field!(
    solution_visible,
    SOLUTION,
    "Show or hide the suggested solution."
);
field!(
    error_label_visible,
    ERROR_LABEL,
    "Show or hide the ERROR prefix in text output. Independent of show_all and hide_all."
);
field!(
    verbose,
    VERBOSE,
    "Show or hide technical details and the captured source."
);
field!(
    source_visible,
    SOURCE,
    "Show or hide the captured source independently."
);

impl Visibility {
    /// Select every field, including technical details.
    pub fn show_all(mut self) -> Self {
        self.set(ALL_FIELDS, true);
        self
    }

    /// Hide every field. Leave the ERROR label setting unchanged.
    pub fn hide_all(mut self) -> Self {
        self.set(ALL_FIELDS, false);
        self
    }
}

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
        let mut mask = self.visibility.0;
        if requested && mask & DETAILS_SET == 0 {
            mask |= DETAILS;
        }
        if requested && mask & SOURCE_SET == 0 {
            mask |= SOURCE;
        }
        let show = |field| mask & field != 0;
        Visible {
            source: self.captured_source().filter(|_| show(SOURCE)),
            error_label: show(ERROR_LABEL),
            code: ErrorCode {
                category: self.code.category.filter(|_| show(CATEGORY)),
                id: self.code.id.filter(|_| show(CODE)),
            },
            failure: self.failure.as_deref().filter(|_| show(FAILURE)),
            reason: self.reason.as_deref().filter(|_| show(REASON)),
            solution: self.solution.as_deref().filter(|_| show(SOLUTION)),
            details: self.detail_text().filter(|_| show(DETAILS)),
        }
    }
}
