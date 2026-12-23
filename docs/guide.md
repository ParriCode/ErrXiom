# ErrXiom guide

“Number too large to fit in target type” tells a Rust developer why parsing failed.
Someone starting a server needs to know which setting to change and which values work.
ErrXiom lets you explain both in one diagnostic.

## Getting started

Follow the [installation steps](../README.md#quick-start) and add `thiserror = "2"`
to your dependencies for this example. Try the [port CLI](../examples/port.rs) from this checkout.

```sh
cargo run --quiet --example port -- 70000
```

```text
ERROR [CLI-001] Could not set the server port

  Reason
    The port must be a whole number between 0 and 65535.

  Solution
    Try a port such as 8080.
```

Here is how the CLI turns a parsing error into that message.

```rust
use errxiom::{Diagnose, ResultExt};
use thiserror::Error;

#[derive(Debug, Error, Diagnose)]
#[category("CLI")]
enum CliError {
    #[code(1)]
    #[error("Invalid port")]
    #[failure("Could not set the server port")]
    #[reason("The port must be a whole number between 0 and 65535.")]
    #[solution("Try a port such as 8080.")]
    #[details("Invalid port: expected an unsigned 16-bit integer.")]
    InvalidPort,
}

fn parse_port(input: &str) -> errxiom::Result<u16> {
    input
        .parse()
        .diagnose_as(CliError::CLI_001)
}
```

On failure, `parse_port` returns a `Diagnosis`. Read its fields directly,
for example `error.code` and `error.reason.as_deref()`. Hidden fields
remain available in memory.

## Migrating from 0.2

Use `errxiom` 0.3 with its re-exported derive 0.2. Replace `configure().apply()`
and `is_verbose()` with an application setting. Read `-v` or `--verbose` once
and render `error.verbose(verbose)` at the boundary. For debug-only
details, use `.verbose(cfg!(debug_assertions) && verbose)`. Hidden messages
remain in memory. Treat every message and interpolated value as public.

Technical details and the source snapshot share `Diagnosis.technical`.
Use `.details(message)` to set the text and `.detail_text()` or
`.captured_source()` to borrow either value regardless of visibility.

`Diagnosis.code` and `Diagnose::code()` now use `&'static ErrorCode`.
The derive handles this automatically. In manual implementations, return
a reference to a constant or select one of several static codes at runtime.
Reading `error.code.id` and `error.code.category` works as before.

### Typed catalog and diagnostics

`CliError::CLI_001` is a constant of type `CliError`. A local alias can use
`const BAD_PORT: CliError = CliError::CLI_001;`. Only unit variants with
both category and explicit ID produce constants. IDs use at least three
digits. The exact category plus underscore and padded ID must form a Rust
identifier without a raw prefix or a collision with a variant. For variants
with data, pass a constructed value to supply the interpolation fields.

Import `errxiom::ResultExt` for operations returning `Result<T, E>` where
`E: Error + 'static`.

```rust
let value = divide(a, b).diagnose()?;
let port = input.parse::<u16>().diagnose_as(CliError::InvalidPort)?;
let text = std::fs::read_to_string(path).context("Could not load settings")?;
let port = input.parse::<u16>()
    .context_as(CliError::CLI_001, errxiom::lfmt!("Could not configure server {index}"))?;
```

On a raw error, `.context()` starts with an empty diagnosis. Call
`.diagnose().context(...)` to retain the error's guidance. On a completed
diagnosis, context replaces only `failure`. Reapplying `.diagnose_as(...)`
replaces the guidance and keeps the previous source and visibility.
Use `.context_as(entry, message)` when you already know the replacement
action. Derived entries skip formatting the original failure.

For dynamic messages, use `errxiom::lfmt!` with either context method.
It accepts the same formatting syntax as `format!` and evaluates its
arguments only on failure. Pass literal messages directly.

`ResultExt` captures the error's type name and Display text once. The
original object is dropped. `diagnosis.captured_source()` holds the snapshot while
`std::error::Error::source(&diagnosis)` returns `None`.

Classify I/O errors by operation and `ErrorKind` before choosing an entry.
For `NotFound`, check the directory path when locating a directory or the
executable and PATH when launching a tool. For `PermissionDenied`, check
access rights. Use general advice for other kinds. Keep raw stderr private.

If you need to inspect or log the original error, do so before conversion.
To keep a typed error and its source chain, call `error.diagnose()` on a
borrowed error instead.

### Add context at the command boundary

Keep the derive and override only the messages that depend on the command.
For example, when importing settings from a file, include the line number.

```rust
let line = 12;
let report = error
    .failure("Could not import server settings")
    .reason(format!("Invalid port on line {line}."))
    .solution("Set the port to 8080 and retry.")
    .details("Expected a u16");
eprintln!("{report}");
```

Calling `.failure()`, `.reason()`, `.solution()` or `.details()` replaces the
corresponding message. Clone the diagnosis first if you need both versions.

### Detail visibility

**Technical details and the captured source are hidden by default.**
Alternate formatting, verbose exports, `.verbose(true)` and `.show_all()`
can reveal both. The last explicit setting for each field wins.

```rust
let public = error.verbose(true).source_visible(false);
eprintln!("{public}");
```

> **Privacy:** `.verbose(false)` hides details and the source in `Display`
> and exports. It leaves them in memory. `{:?}`, `dbg!` and returning
> `Err(diagnosis)` from `main` use `Debug` and can reveal both, even in
> release builds. Print with `eprintln!("{error}")` and return
> `ExitCode::FAILURE`. If the source might contain credentials, skip
> capture with `.map_err(|_| CliError::CLI_001.diagnose())`.

In the earlier import example,
`.details("Expected a u16")` stores the message in the report. Printing
`{report}` shows the failure, reason and solution. Use `{report:#}` to
include the details for one print.

> `diagnose()` formats technical details even when hidden. If formatting is
> expensive, call `.details(...)` only when you need the extra information.

```rust
eprintln!("{report:#}"); // Includes "Expected a u16".
eprintln!("{report}");   // Back to the default output.
```

To keep details visible every time you use this report, call
`.verbose(true)`.
Changing the message later keeps that setting.

```rust
let report = report.verbose(true).details("Value exceeds u16::MAX");
eprintln!("{report}"); // Includes "Value exceeds u16::MAX".
```

An explicit
`.verbose(false)` on a report takes priority over that default,
`{report:#}` and verbose exports. The message remains available in
`report.detail_text()`. If no message was supplied, the section stays absent.

### Field visibility

Select fields on each diagnosis.

```rust
let brief = error.hide_all().code_visible(true).failure_visible(true);
eprintln!("{brief}");
```

## Forward a wrapped error

Use `#[diagnose(transparent)]` when a variant wraps an error that already
implements `Diagnose`. For example, an application can reuse the diagnostic
from `CliError` and define its own errors alongside it.

```rust
#[derive(Debug, thiserror::Error, errxiom::Diagnose)]
#[error(transparent)]
#[diagnose(transparent)]
#[category("APP")]
enum AppError {
    Cli(#[from] CliError),

    #[error("Missing configuration")]
    #[code(1)]
    #[failure("Could not load configuration")]
    MissingConfig,
}
```

`AppError::Cli` forwards each accessor directly. Calling `code()` reads the
inner code without building a report. Calling `diagnose()` preserves the
inner report, including custom visibility. Only `MissingConfig` uses `APP`.

On an enum, `#[diagnose(transparent)]` delegates by default. Any variant with
its own code or message defines its entire diagnostic locally. The enum
category alone does not disable delegation. To delegate just one variant,
place `#[diagnose(transparent)]` directly on it instead.

A transparent variant must have exactly one named or unnamed field whose
type implements `Diagnose`. An explicit `#[diagnose(transparent)]` on a variant
can be combined with `failure`, `reason`, `solution` or `details` to replace
those messages. The inner report keeps its code, visibility and any messages
you leave unspecified. For example, `#[reason("Could not read {source}")]`
replaces the reason when the wrapped field is named `source`.
A transparent variant cannot declare its own `code`.

## Common compile errors

`#[derive(Diagnose)]` checks your attributes at compile time.

### Duplicate codes

```rust,compile_fail
#[derive(errxiom::Diagnose)]
#[category("DOC")]
enum Invalid {
    #[code(1)]
    First,
    #[code(1)]
    Second,
}
```

```text
error: Duplicate code 1 in Invalid
 --> tests/ui/duplicate_code.rs:6:12
  |
6 |     #[code(1)]
  |            ^
```

Give `Second` a unique ID such as `#[code(2)]`. Each numeric code must be unique within its enum.

### Unknown fields

```rust,compile_fail
#[derive(errxiom::Diagnose)]
#[category("DOC")]
enum Invalid {
    #[code(1)]
    #[failure("Missing {path}")]
    Missing { name: String },
}
```

```text
error: Unknown field '{path}' on Missing
 --> tests/ui/unknown_field.rs:5:15
  |
5 |     #[failure("Missing {path}")]
  |               ^^^^^^^^^^^^^^^^
```

Replace `{path}` with `{name}`. Placeholders must match fields on the same variant.

### Other attribute errors

| Problem | Fix |
| --- | --- |
| Misplaced attribute | Put `#[category]` on the enum. Put `#[code]`, `#[failure]`, `#[reason]`, `#[solution]` and `#[details]` on variants. |
| Empty message | Omit the attribute if you have no message. Empty and whitespace-only strings are rejected. |
| Unsupported format specifier | Use `{value}` instead of `{value:?}`. Fields must implement `Display`. |

## Best practices

- Name the failed action, explain the constraint and suggest a value or command the user can try.
- Keep published codes stable so scripts can recognize errors when wording changes.
- Keep secrets out of every field. Hidden details remain accessible through Rust's `Debug` output.
- Write diagnostics to stderr so piped commands can read application data from stdout.

## How it works


The derive generates a `Diagnose` implementation. Each renderer applies the visibility
settings when it reads the diagnosis, so the same diagnosis can serve several outputs.

```mermaid
classDiagram
    class Diagnose {
        <<trait>>
        +diagnose() Diagnosis
    }
    CliError ..|> Diagnose : implements
    Diagnose ..> Diagnosis : creates
    Diagnosis *-- ErrorCode
    Diagnosis *-- Visibility
    Diagnosis *-- Technical
    Technical *-- Source
    Compact --> Diagnosis : borrows
```

## References

### Attribute reference

All ErrXiom attributes are optional. Put `category` on the enum and `code` on a variant.
Explicit IDs must be unique within the enum and fit in a `u16`.
The four message attributes (`failure`, `reason`, `solution`, `details`) accept
`{name}` or `{0}` for fields implementing `Display`. Use `{{` and `}}` for literal braces.
The derive rejects blank messages, unknown fields and format specifiers at compile time.

### Output formats

Exports include `source_type` and `source_message` after `details`. Hidden
or missing values become null in JSON and TOON, empty cells in CSV,
empty elements in XML and omitted keys in TOML.

Plain text and `.compact()` are built in. Enable `color` for `.colored()` or the matching
feature for JSON, CSV, TOML, TOON or XML. For example, `json` enables `.to_json()?`.
See the [format examples](../examples/formats.rs) or run `cargo doc --all-features --no-deps --open`.
