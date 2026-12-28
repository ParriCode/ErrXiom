---
name: errxiom
description: Design and write Rust error handling with the ErrXiom crate, so every failure has a stable code and tells the user how to fix it. Use when a project depends on errxiom, or when defining, propagating, matching, displaying, logging, serializing or testing errors with Diagnose, Diagnosis or ResultExt, writing CLI or HTTP error output, or migrating from anyhow or plain thiserror.
---

# Write Rust code with ErrXiom

ErrXiom separates three questions most error code mixes together:

| Question | Answered by | Where |
| --- | --- | --- |
| What can go wrong, and how is it fixed? | An enum deriving `Diagnose` | Once, in the domain |
| What were we doing? | `.context_as()`, `.context_by()`, `.context()` | At each call site |
| How much do we reveal, and in what format? | Visibility and renderers | Once, at the boundary |

Keep them separate. Domain code never prints, picks a format or checks
`--verbose`. Boundaries never write advice.

Read these when they apply:

- [references/boundaries.md](references/boundaries.md): CLI, HTTP, logs, agents and export formats.
- [references/migrating.md](references/migrating.md): replacing `anyhow`, `Box<dyn Error>` or plain `thiserror`.

The `*_CODE` constants, `public_view()` and `verbose_view()` need errxiom 0.4.1
or later. `CODES` and captured causes need errxiom 0.5.1 or later. Check
`Cargo.toml` first.

## 1. Define the guidance once

```rust
use errxiom::{Diagnose, ResultExt, lfmt};
use std::{collections::HashMap, fs, io, path::Path};
use thiserror::Error;

#[derive(Debug, Error, Diagnose)]
#[category("CFG")]
enum ConfigError {
    #[code(1)]
    #[error("invalid port")]
    #[failure("Could not set the server port")]
    #[reason("The port must be a whole number between 0 and 65535.")]
    #[solution("Try a port such as 8080.")]
    #[details("Expected an unsigned 16-bit integer.")]
    InvalidPort,

    #[code(2)]
    #[error("missing option {name}")]
    #[failure("Could not load the settings")]
    #[reason("The option '{name}' is required.")]
    #[solution("Add '{name} = <value>' to the settings file.")]
    MissingOption { name: String },
}
```

**Split variants by the fix, not by the cause.** `70000` and `abc` are both
`InvalidPort` because the user does the same thing. A missing file and a denied
one are two variants because the advice differs.

**Write messages for the person who has to act:**

| Attribute | Answers | Weak | Strong |
| --- | --- | --- | --- |
| `failure` | What was the user trying to do? | `Parse error` | `Could not set the server port` |
| `reason` | Which rule was broken? | `Invalid value` | `The port must be a whole number between 0 and 65535.` |
| `solution` | What do they do now? | `Check your input` | `Try a port such as 8080.` |
| `details` | What does a developer need? | A copy of `reason` | `Expected an unsigned 16-bit integer.` |

- `#[error("...")]` is the Rust error text. It becomes the captured source, not user output.
- Omit an attribute when you have nothing useful to say. Blank ones don't compile.
- Templates take `{field}` or `{0}` with `Display`, not `{field:?}`. Write literal braces as `{{` and `}}`.
- Only `details` and the source are hidden by default. Never interpolate secrets,
  tokens or raw stderr anywhere.
- Give each enum its own category. The derive rejects repeated codes within an
  enum but cannot see other enums, and equal codes match each other.
- Published codes are permanent: never reuse or renumber them. Rewording is free.

The derive generates these constants:

| Constant | Type | Generated for | Use it to |
| --- | --- | --- | --- |
| `ConfigError::INVALID_PORT_CODE` | `ErrorCode` | Every variant with its own code, even with fields | **Recognize** one later |
| `ConfigError::CODES` | `&[ErrorCode]` | Every enum, in declaration order | **List** its codes |

Create errors with the variant itself, such as `ConfigError::InvalidPort`. Older
code may use its alias `ConfigError::CFG_001`. Don't write new ones.

## 2. Reuse an entry, change the action

This is the main reason to use ErrXiom. Don't add a variant or repeat advice
because another operation fails the same way. Keep the entry and say what this
caller was doing:

```rust
fn parse_port(input: &str, line: usize) -> errxiom::Result<u16> {
    input.parse().context_as(
        ConfigError::InvalidPort,
        lfmt!("Could not read the port on line {line}"),
    )
}
```

```text
ERROR [CFG-001] Could not read the port on line 12

  Reason
    The port must be a whole number between 0 and 65535.

  Solution
    Try a port such as 8080.
```

Use `lfmt!` instead of `format!`: success never formats, allocates or evaluates
its arguments. Pass plain literals directly.

## 3. Classify foreign errors in one function

One `io::Error` can need several kinds of advice. Write the decision once and
share it between operations with the same fixes:

```rust
#[derive(Debug, Error, Diagnose)]
#[category("FILE")]
enum FileError {
    #[code(1)]
    #[error("file not found")]
    #[failure("Could not open the file")]
    #[reason("The file does not exist.")]
    #[solution("Check the path and the working directory.")]
    Missing,

    #[code(2)]
    #[error("file access denied")]
    #[failure("Could not open the file")]
    #[reason("Access was denied.")]
    #[solution("Check the file permissions.")]
    Denied,

    #[code(3)]
    #[error("file unreadable")]
    #[failure("Could not open the file")]
    #[solution("Check that the disk is available and retry.")]
    Unreadable,
}

fn classify_file(error: &io::Error) -> FileError {
    match error.kind() {
        io::ErrorKind::NotFound => FileError::Missing,
        io::ErrorKind::PermissionDenied => FileError::Denied,
        _ => FileError::Unreadable,
    }
}

fn read_settings(path: &Path) -> errxiom::Result<String> {
    fs::read_to_string(path).context_by(classify_file, "Could not read the settings")
}

fn read_template(path: &Path) -> errxiom::Result<String> {
    fs::read_to_string(path).context_by(classify_file, "Could not read the template")
}
```

- Classify by typed data such as `kind()`, never by message text.
- Always include a fallback with honest, general advice. Don't claim a cause you
  haven't confirmed.
- Use a different classifier when the same kind means something else. `NotFound`
  is a wrong path when reading a file, but a missing program when launching one.

## 4. Choose the conversion

`errxiom::Result<T>` is `Result<T, Diagnosis>`. A bare `?` on another error type
does not compile, so convert it:

| You have | Write |
| --- | --- |
| A typed error with the right messages | `.diagnose()?` |
| Any error, one fix for all failures | `.diagnose_as(entry)?` |
| Any error, the fix depends on it | `.diagnose_by(classify)?` |
| The same, plus a caller-specific first line | `.context_as(entry, "...")?` or `.context_by(classify, "...")?` |
| A `Diagnosis`, only the first line changes | `.context("...")?` |
| An `Option` | `.ok_or(entry).diagnose()?` |
| A failed check, no underlying error | `return Err(entry.diagnose());` |

```rust
fn option<'a>(settings: &'a HashMap<String, String>, name: &str) -> errxiom::Result<&'a str> {
    settings
        .get(name)
        .map(String::as_str)
        .ok_or_else(|| ConfigError::MissingOption { name: name.into() })
        .diagnose()
}

fn server_port(settings: &HashMap<String, String>) -> errxiom::Result<u16> {
    let port = option(settings, "port").context("Could not start the server")?;
    port.parse().diagnose_as(ConfigError::InvalidPort)
}
```

Three traps:

1. **`.context()` on a typed error loses its guidance.** It only keeps the code
   and advice of an existing `Diagnosis`. Write `.diagnose().context("...")`.
2. **Every method taking an entry or a classifier replaces the code**, even on a
   `Diagnosis`. Classify once, near the failure. Above that, use only `.context()`.
3. **Conversion drops the original error**, keeping its type name, its text and the
   text of its causes. Retry, recover or read its fields first.

## 5. Adjust a single diagnosis

For a one-off case, edit the diagnosis instead of adding a near-duplicate variant.
The code stays and other uses of the entry don't change:

```rust
fn admin_port(input: &str) -> errxiom::Result<u16> {
    let port = parse_port(input, 1)?;
    if port < 1024 {
        return Err(ConfigError::InvalidPort
            .diagnose()
            .reason(format!("Port {port} is reserved by the system."))
            .solution("Choose a port from 1024 upwards."));
    }
    Ok(port)
}
```

If a caller must react differently to that case, give it its own code instead.

## 6. Combine domains without copying messages

Return `errxiom::Result` when callers only propagate and report. Keep a typed
enum when callers need to inspect variants, typically in a library. Combine
typed enums with transparent variants:

```rust
#[derive(Debug, Error, Diagnose)]
#[error(transparent)]
#[diagnose(transparent)]
#[category("APP")]
enum AppError {
    // Keeps CFG codes and messages.
    Config(#[from] ConfigError),

    // Keeps the FILE code, failure and reason. Replaces only the solution.
    #[diagnose(transparent)]
    #[solution("Run the installer again to restore the file.")]
    File(#[from] FileError),

    // Defined here, so it uses APP.
    #[error("already running")]
    #[code(1)]
    #[failure("Could not start the server")]
    #[reason("Another instance is running.")]
    #[solution("Stop it and try again.")]
    AlreadyRunning,
}
```

- With `#[from]`, functions returning `Result<T, AppError>` can use a bare `?`.
- A transparent variant has exactly one field and no `#[code]`.
- To override one message, repeat `#[diagnose(transparent)]` on the variant.
  Without it, the variant becomes a new local definition and loses the inner code.
- Transparent variants get no constants and don't appear in `CODES`. Use the inner enum's.

## 7. Decide by variant or code, never by text

| You have | Use |
| --- | --- |
| The enum | An exhaustive `match` without `_`, so a new variant doesn't compile until you handle it |
| Only a `Diagnosis` | The `*_CODE` constants, with a safe `_` arm |
| A need to cover every code, such as translations | `CODES` |

```rust
fn exit_status(diagnosis: &errxiom::Diagnosis) -> u8 {
    match *diagnosis.code {
        ConfigError::INVALID_PORT_CODE | ConfigError::MISSING_OPTION_CODE => 2,
        FileError::DENIED_CODE => 3,
        AppError::ALREADY_RUNNING_CODE => 4,
        _ => 1,
    }
}
```

Hiding the code from output doesn't affect this. `ErrorCode` is `Copy` and works
with `==`, `HashMap` and sorting, for example to count failures by code.

`CODES` only lists the enum's own codes. Join the lists of each enum to check a
whole application:

```rust
fn published_codes() -> Vec<String> {
    [ConfigError::CODES, FileError::CODES, AppError::CODES]
        .concat()
        .iter()
        .map(ToString::to_string)
        .collect()
}
```

## 8. Render once

```rust
fn report(error: errxiom::Diagnosis, verbose: bool) {
    eprintln!("{}", error.verbose(verbose));
}
```

| Need | Use |
| --- | --- |
| Terminal | `{d}`, or `{d:#}` to request details and source |
| One line | `d.compact()` |
| Web client | `d.public_view()`, never includes details or source |
| Script or agent | `d.to_json()?` with the `json` feature |
| Only some fields | `d.hide_all().code_visible(true).failure_visible(true)` |

Never show `{:?}` or return `Err(diagnosis)` from `main`: `Debug` reveals hidden
fields. If the original error may hold credentials, don't capture it at all:
`.map_err(|_| entry.diagnose())`.

## 9. Test the contract

Assert codes, not wording. Test at the layer whose behavior depends on the code,
so a later reclassification breaks the test:

```rust
#[test]
fn missing_port_keeps_its_code_through_context() {
    let error = server_port(&HashMap::new()).unwrap_err();
    assert_eq!(*error.code, ConfigError::MISSING_OPTION_CODE);
    assert_eq!(exit_status(&error), 2);
}
```

## Review checklist

- Could the user fix the problem from `reason` and `solution` alone?
- Is any advice repeated that `.context_as()` or a classifier could share?
- Does any code read messages, `to_string()` or `source_type` to decide?
- Could a `match` on the enum replace a `match` on codes that needs `_`?
- Does any later call replace a code that something above depends on?
- Does `.context()` run on a typed error that should be diagnosed first?
- Can details, source or `Debug` output reach an untrusted reader?
