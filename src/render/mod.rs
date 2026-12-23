//! Borrowed display adapters and optional structured exports.
//! The caller selects the output stream and whether to include technical details.

use crate::Diagnosis;
use std::fmt;

#[cfg(any(
    feature = "json",
    feature = "csv",
    feature = "toml",
    feature = "toon",
    feature = "xml"
))]
mod export;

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
    let mut started = d.error_label;
    if started {
        f.write_str(labels[0])?;
    }
    if !d.code.is_empty() {
        if started {
            f.write_str(" ")?;
        }
        write!(f, "[{}]", d.code)?;
        started = true;
    }
    if let Some(text) = d.failure {
        if started {
            f.write_str(" ")?;
        }
        f.write_str(text)?;
        started = true;
    }
    for (label, text) in [
        (labels[1], d.reason),
        (labels[2], d.solution),
        (labels[3], d.details),
    ] {
        if let Some(text) = text {
            if started {
                f.write_str("\n\n  ")?;
            }
            write!(f, "{label}\n    {text}")?;
            started = true;
        }
    }
    if let Some(source) = d.source {
        if started {
            f.write_str("\n\n  ")?;
        }
        write!(f, "{}\n    {}\n    ", labels[4], source.kind)?;
        inline(f, &source.message)?;
    }
    Ok(())
}

impl fmt::Display for Compact<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let d = self.0.visible(f.alternate());
        let mut started = d.error_label;
        if started {
            f.write_str("ERROR")?;
        }
        if !d.code.is_empty() {
            if started {
                f.write_str(" ")?;
            }
            f.write_str("[")?;
            started = true;
            if let Some(category) = d.code.category {
                inline(f, category)?;
                if d.code.id.is_some() {
                    f.write_str("-")?;
                }
            }
            if let Some(id) = d.code.id {
                write!(f, "{id:03}")?;
            }
            f.write_str("]")?;
        }
        for (sep, text) in [
            (" ", d.failure),
            (" | ", d.reason),
            (" | ", d.solution),
            (" | ", d.details),
            (" | ", d.source.map(|s| s.kind)),
            (": ", d.source.map(|s| s.message.as_str())),
        ] {
            if let Some(text) = text {
                if started {
                    f.write_str(sep)?;
                }
                started = true;
                inline(f, text)?;
            }
        }
        Ok(())
    }
}

fn inline(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    use fmt::Write;
    for c in text.chars() {
        if c.is_control() {
            write!(f, "{}", c.escape_default())?;
        } else {
            f.write_char(c)?;
        }
    }
    Ok(())
}
