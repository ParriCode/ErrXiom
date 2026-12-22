//! Field selection shared by text renderers and structured exports.
use crate::{Diagnosis, ErrorCode};
use std::sync::atomic::{AtomicU8, Ordering};

const CATEGORY: u8 = 1 << 0;
const CODE: u8 = 1 << 1;
const FAILURE: u8 = 1 << 2;
const REASON: u8 = 1 << 3;
const SOLUTION: u8 = 1 << 4;
const DETAILS: u8 = 1 << 5;
const ERROR_LABEL: u8 = 1 << 6;
const DEFAULTS: u8 = CATEGORY | CODE | FAILURE | REASON | SOLUTION;
const ALL_FIELDS: u8 = DEFAULTS | DETAILS;
static GLOBAL: AtomicU8 = AtomicU8::new(DEFAULTS | ERROR_LABEL);

/// A set of field overrides. The default inherits all fields.
/// Use [`configure`] to change the process defaults.
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Visibility {
    // A bit outside 'selected' inherits its value at render time.
    selected: u8,
    enabled: u8,
}

/// Start a process-wide update. Only fields selected before [`Visibility::apply`]
/// change. All fields except technical details are initially visible.
pub fn configure() -> Visibility {
    Visibility::default()
}

/// Read the process-wide default for technical details.
pub fn is_verbose() -> bool {
    GLOBAL.load(Ordering::Relaxed) & DETAILS != 0
}

impl Visibility {
    fn resolve(self, base: u8) -> u8 {
        (base & !self.selected) | self.enabled
    }

    fn set(&mut self, bits: u8, show: bool) {
        self.selected |= bits;
        if show {
            self.enabled |= bits;
        } else {
            self.enabled &= !bits;
        }
    }

    /// Atomically update the selected process defaults across all threads.
    pub fn apply(self) {
        // This byte is the entire shared state. No other data needs publishing.
        GLOBAL.update(Ordering::Relaxed, Ordering::Relaxed, |old| {
            self.resolve(old)
        });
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
field!(verbose, DETAILS, "Show or hide technical details.");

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
        let global = GLOBAL.load(Ordering::Relaxed);
        let mask = self
            .visibility
            .resolve(if requested { global | DETAILS } else { global });
        let show = |field| mask & field != 0;
        Visible {
            error_label: show(ERROR_LABEL),
            code: ErrorCode {
                category: self.code.category.filter(|_| show(CATEGORY)),
                id: self.code.id.filter(|_| show(CODE)),
            },
            failure: self.failure.as_deref().filter(|_| show(FAILURE)),
            reason: self.reason.as_deref().filter(|_| show(REASON)),
            solution: self.solution.as_deref().filter(|_| show(SOLUTION)),
            details: self.details.as_deref().filter(|_| show(DETAILS)),
        }
    }
}
