//! Compare the original error with both display modes of one diagnosis.

use errxiom::Diagnose;
use std::io;
use thiserror::Error;

#[derive(Debug, Error, Diagnose)]
#[category("GIT")]
enum GitError {
    #[code(1)]
    #[error("Repository lookup failed: {source}")]
    #[failure("Could not register repository '{name}'")]
    #[reason("The specified directory does not exist.")]
    #[solution("Check the directory path and try again.")]
    RepositoryNotFound {
        name: String,
        #[source]
        source: io::Error,
    },

    #[code(2)]
    #[error("Invalid revision")]
    InvalidRevision,
}

fn main() {
    // Simulate a missing directory without touching the filesystem.
    let source = io::Error::new(io::ErrorKind::NotFound, "directory missing");
    let error = GitError::RepositoryNotFound {
        name: "backend".into(),
        source,
    };
    let mut diagnosis = error.diagnose();

    // Only the error kind is safe to share here. A real source may contain paths.
    if let GitError::RepositoryNotFound { source, .. } = &error {
        diagnosis.details = Some(format!("Filesystem error kind: {:?}", source.kind()));
    }

    println!("Original error\n{error}");
    println!("\nNormal\n{diagnosis}");
    println!("\nVerbose\n{diagnosis:#}");
    println!("\nCode only\n{}", GitError::InvalidRevision.diagnose());
}
