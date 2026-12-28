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
//! # Attach an action to a failure
//!
//! [`ResultExt`] captures the error type, Display text and causes on failure.
//! Verbose output can expose private data. Use `.source_visible(false)` to suppress it.
//! Propagate it with `?` and render it at the output boundary.
//! Use the operation and the typed cause to select recovery advice.
//!
//! ```
//! use errxiom::{Diagnose, ResultExt};
//! use std::io::{self, ErrorKind};
//!
//! #[derive(Debug, thiserror::Error, Diagnose)]
//! #[category("IO")]
//! enum Access {
//!     #[code(1)]
//!     #[error("directory missing")]
//!     #[solution("Check the directory path.")]
//!     Directory,
//!     #[code(2)]
//!     #[error("executable missing")]
//!     #[solution("Check the installation and PATH.")]
//!     Executable,
//!     #[code(3)]
//!     #[error("permission denied")]
//!     #[solution("Check access permissions.")]
//!     Denied,
//!     #[code(4)]
//!     #[error("I/O failure")]
//!     Other,
//! }
//!
//! fn classify(kind: ErrorKind, launching: bool) -> Access {
//!     match kind {
//!         ErrorKind::NotFound if launching => Access::Executable,
//!         ErrorKind::NotFound => Access::Directory,
//!         ErrorKind::PermissionDenied => Access::Denied,
//!         _ => Access::Other,
//!     }
//! }
//!
//! fn launch(result: io::Result<()>) -> errxiom::Result<()> {
//!     result.context_by(|cause| classify(cause.kind(), true), "Could not start the tool")
//! }
//! let error = launch(Err(ErrorKind::NotFound.into())).unwrap_err();
//! assert_eq!(error.code.to_string(), "IO-002");
//! assert_eq!(classify(ErrorKind::NotFound, false).code().id, Some(1));
//! assert_eq!(classify(ErrorKind::PermissionDenied, true).code().id, Some(3));
//! assert_eq!(classify(ErrorKind::Other, false).code().id, Some(4));
//! ```
//!
//! # Customize messages
//!
//! [`Diagnosis::failure`], [`Diagnosis::reason`], [`Diagnosis::solution`] and
//! [`Diagnosis::details`] replace messages on one diagnosis. Use the corresponding
//! `*_visible(bool)` methods to control output independently.
//!
//! # Select visible fields
//!
//! Each diagnosis controls its own output.
//! All supplied fields except details and source are visible initially. Per-diagnosis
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
//! let d = Input::Invalid.diagnose().category_visible(false);
//! assert_eq!(d.to_string(), "ERROR [001] Invalid input");
//! assert_eq!(d.hide_all().category_visible(true).to_string(), "ERROR [CLI]");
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
//! assert_eq!(report.detail_text(), Some("NotFound"));
//! assert!(!report.to_string().contains("NotFound"));
//! assert!(format!("{report:#}").contains("NotFound"));
//! ```
//!
//! An explicit `.verbose(false)` overrides `{:#}` or
//! `to_json_verbose`. Without an override, those formats request details and source.
//! Hidden fields remain available through `Debug`, including when `main`
//! returns `Err(diagnosis)`. For user-facing output, print with `Display`
//! and return [`std::process::ExitCode::FAILURE`].
//!
//! # Cargo features
//!
//! [`Diagnosis::compact`] produces a single line. Enable `color` for ANSI labels.
//! Enable `serde` for `Diagnosis::public_view` and `Diagnosis::verbose_view`, which
//! work with any Serde serializer. The public view always omits details and source.
//! Enable `json` for `Diagnosis::to_json` and `Diagnosis::to_json_verbose`, which
//! respect [`Diagnosis::verbose`].

extern crate self as errxiom;

mod diagnosis;
mod errorcode;
pub mod render;
mod result;
mod visibility;

#[doc(hidden)]
pub use diagnosis::build as __build_diagnosis;
pub use diagnosis::{Diagnose, Diagnosis, Technical};
pub use errorcode::ErrorCode;
#[cfg(feature = "serde")]
pub use render::DiagnosisView;
#[doc(hidden)]
pub use result::LazyFormat;
pub use result::{Result, ResultExt, Source};
pub use visibility::Visibility;

pub use errxiom_derive::Diagnose;
