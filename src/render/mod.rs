//! Borrowed display adapters and optional structured exports.
//! The caller selects the output stream and whether to include technical details.

use crate::Diagnosis;
use std::fmt::{self, Write};

#[cfg(feature = "serde")]
mod export;
#[cfg(feature = "serde")]
pub use export::DiagnosisView;

/// A borrowed single-line view. Alternate formatting requests technical details.
pub struct Compact<'a>(&'a Diagnosis);

/// A borrowed view with ANSI-colored labels. Use only on compatible terminals.
#[cfg(feature = "color")]
pub struct Colored<'a>(&'a Diagnosis);

impl Diagnosis {
    /// Format on one line, escaping control characters in messages.
    pub fn compact(&self) -> Compact<'_> {
        Compact(self)
    }

    /// Request ANSI colors explicitly. The application controls terminal detection.
    #[cfg(feature = "color")]
    pub fn colored(&self) -> Colored<'_> {
        Colored(self)
    }
}

impl fmt::Display for Diagnosis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        multiline(self, f, false)
    }
}

#[cfg(feature = "color")]
impl fmt::Display for Colored<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        multiline(self.0, f, true)
    }
}

fn multiline(d: &Diagnosis, f: &mut fmt::Formatter<'_>, color: bool) -> fmt::Result {
    let d = d.visible(f.alternate());
    let labels = if color {
        [
            "\x1b[1;31mERROR\x1b[0m",
            "\x1b[33mReason\x1b[0m",
            "\x1b[32mSolution\x1b[0m",
            "\x1b[36mTechnical details\x1b[0m",
            "\x1b[36mSource\x1b[0m",
        ]
    } else {
        ["ERROR", "Reason", "Solution", "Technical details", "Source"]
    };
    let mut out = Output { f, started: false };
    if d.error_label {
        out.part("")?.write_str(labels[0])?;
    }
    if !d.code.is_empty() {
        write!(out.part(" ")?, "[{}]", d.code)?;
    }
    if let Some(text) = d.failure {
        out.part(" ")?.write_str(text)?;
    }
    for (label, text) in [
        (labels[1], d.reason),
        (labels[2], d.solution),
        (labels[3], d.details),
    ] {
        if let Some(text) = text {
            write!(out.part("\n\n  ")?, "{label}\n    {text}")?;
        }
    }
    if let Some(source) = d.source {
        let f = out.part("\n\n  ")?;
        write!(f, "{}\n    {}\n    ", labels[4], source.kind)?;
        Inline(f).write_str(&source.message)?;
    }
    Ok(())
}

impl fmt::Display for Compact<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let d = self.0.visible(f.alternate());
        let mut out = Output { f, started: false };
        if d.error_label {
            out.part("")?.write_str("ERROR")?;
        }
        if !d.code.is_empty() {
            write!(Inline(out.part(" ")?), "[{}]", d.code)?;
        }
        for (separator, text) in [
            (" ", d.failure),
            (" | ", d.reason),
            (" | ", d.solution),
            (" | ", d.details),
            (" | ", d.source.map(|s| s.kind)),
            (": ", d.source.map(|s| s.message.as_str())),
        ] {
            if let Some(text) = text {
                Inline(out.part(separator)?).write_str(text)?;
            }
        }
        Ok(())
    }
}

/// Separates each part of the output from the one before it.
struct Output<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
    started: bool,
}

impl<'b> Output<'_, 'b> {
    /// Start a part and return the formatter to write it.
    fn part(&mut self, separator: &str) -> Result<&mut fmt::Formatter<'b>, fmt::Error> {
        if std::mem::replace(&mut self.started, true) {
            self.f.write_str(separator)?;
        }
        Ok(self.f)
    }
}

/// Keeps text on one line by escaping its control characters.
struct Inline<'a, 'b>(&'a mut fmt::Formatter<'b>);

impl fmt::Write for Inline<'_, '_> {
    // Write the text between control characters in one piece, because unbuffered
    // outputs such as stderr make a system call for every write.
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let mut start = 0;
        for (i, c) in text.char_indices().filter(|(_, c)| c.is_control()) {
            self.0.write_str(&text[start..i])?;
            write!(self.0, "{}", c.escape_default())?;
            start = i + c.len_utf8();
        }
        self.0.write_str(&text[start..])
    }
}
