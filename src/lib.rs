//! Explain typed errors at the CLI boundary.
//!
//! Derive [`Diagnose`](derive@Diagnose) on an enum that implements
//! [`std::error::Error`]. Both `category` and `code` are optional.
//! Explicit IDs must be unique within the enum. Use `{0}` for tuple fields or `{name}` for
//! named fields. Each referenced field must implement [`std::fmt::Display`].
//!
//! ```
//! use errxiom::Diagnose;
//! use thiserror::Error;
//!
//! #[derive(Debug, Error, Diagnose)]
//! #[category("CFG")]
//! enum ConfigError {
//!     #[code(4)]
//!     #[error("Unknown option {0}")]
//!     #[failure("Could not read option '{0}'")]
//!     #[solution("Run with --help to list available options.")]
//!     UnknownOption(String),
//! }
//!
//! let error = ConfigError::UnknownOption("--colour".into());
//! let diagnosis = error.diagnose();
//! assert_eq!(diagnosis.code.to_string(), "CFG-004");
//! assert_eq!(diagnosis.failure.as_deref(), Some("Could not read option '--colour'"));
//! ```
//!
//! [`Diagnose::diagnose`] preserves the original error. Edit the resulting
//! [`Diagnosis`] before printing or exporting it. Only interpolate public
//! values. Normal output includes every field referenced in a message.
//!
//! # Customize messages
//!
//! [`Diagnosis::failure`], [`Diagnosis::reason`], [`Diagnosis::solution`] and
//! [`Diagnosis::details`] replace messages on one diagnosis. Use the corresponding
//! `*_visible(bool)` methods to control output independently.
//!
//! # Select visible fields
//!
//! [`configure`] changes process defaults when [`Visibility::apply`] is called.
//! All supplied fields except details are visible initially. Per-diagnosis
//! settings take precedence for every output format.
//!
//! ```
//! use errxiom::Diagnose;
//! #[derive(Debug, thiserror::Error, Diagnose)]
//! #[category("CLI")]
//! enum Input {
//!     #[error("bad input")]
//!     #[code(1)]
//!     #[failure("Invalid input")]
//!     Invalid,
//! }
//! let d = Input::Invalid.diagnose();
//! errxiom::configure().category_visible(false).apply();
//! assert_eq!(d.to_string(), "ERROR [001] Invalid input");
//! assert_eq!(d.hide_all().category_visible(true).to_string(), "ERROR [CLI]");
//! errxiom::configure().category_visible(true).apply();
//! ```
//!
//! # Add details for verbose output
//!
//! Keep category and code stable across releases. The derive never copies
//! the source chain. Add technical details explicitly when safe to share.
//!
//! ```
//! use errxiom::Diagnose;
//!
//! #[derive(Debug, thiserror::Error, Diagnose)]
//! #[category("DOC")]
//! enum Problem {
//!     #[code(1)]
//!     #[error("missing input {name}")]
//!     #[failure("Cannot open {name}")]
//!     #[reason("The note is missing.")]
//!     #[solution("Check the note name.")]
//!     #[details("NotFound")]
//!     Missing { name: String },
//! }
//!
//! let report = Problem::Missing { name: "Guide.md".into() }.diagnose();
//! assert_eq!(report.code.to_string(), "DOC-001");
//! assert_eq!(report.details.as_deref(), Some("NotFound"));
//! assert!(!report.to_string().contains("NotFound"));
//! assert!(format!("{report:#}").contains("NotFound"));
//! ```
//!
//! Set the process default with `configure().verbose(true).apply()`. An explicit
//! [`Diagnosis::verbose`] overrides that default and even `{:#}` or
//! `to_*_verbose`. Without an override, those formats request details.
//!
//! # Cargo features
//!
//! [`Diagnosis::compact`] produces a single line. Enable `color` for ANSI labels.
//! Enable `json`, `csv`, `toml`, `toon` or `xml` for the corresponding
//! `to_*` method on [`Diagnosis`]. All formats respect [`Diagnosis::verbose`].

extern crate self as errxiom;

mod diagnosis;
mod errorcode;
pub mod render;
mod visibility;

pub use diagnosis::{Diagnose, Diagnosis};
pub use errorcode::ErrorCode;
pub use visibility::{Visibility, configure, is_verbose};

pub use errxiom_derive::Diagnose;
