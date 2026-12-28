//! Select recovery advice from the I/O error when locating a repository.
//! Run with `cargo run --example example-04 -- .` or replace `.` with a missing path.

use errxiom::{Diagnose, ResultExt};
use std::{env, fs, io, path::PathBuf, process::ExitCode};

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("IO")]
enum IoError {
    #[code(1)]
    #[error("path not found")]
    #[failure("Could not locate the path")]
    #[reason("A path component does not exist.")]
    #[solution("Check the spelling and the working directory.")]
    Missing,
    #[code(2)]
    #[error("permission denied")]
    #[failure("Could not access the path")]
    #[reason("Access was denied.")]
    #[solution("Check your permissions on the parent directories.")]
    Denied,
    #[code(3)]
    #[error("not a directory")]
    #[failure("Could not traverse the path")]
    #[reason("A parent component is not a directory.")]
    #[solution("Choose a path whose parents are directories.")]
    NotDirectory,
    #[code(4)]
    #[error("I/O failure")]
    #[failure("Could not resolve the path")]
    #[solution("Check that the filesystem is available and retry.")]
    Other,
}

fn classify_io(error: &io::Error) -> IoError {
    match error.kind() {
        io::ErrorKind::NotFound => IoError::Missing,
        io::ErrorKind::PermissionDenied => IoError::Denied,
        io::ErrorKind::NotADirectory => IoError::NotDirectory,
        _ => IoError::Other,
    }
}

fn locate(path: Option<PathBuf>) -> errxiom::Result<PathBuf> {
    let path = match path {
        Some(path) => path,
        None => env::current_dir().diagnose_by(classify_io)?,
    };
    fs::canonicalize(path).context_by(classify_io, "Could not locate the repository")
}

fn main() -> ExitCode {
    match locate(env::args_os().nth(1).map(PathBuf::from)) {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
