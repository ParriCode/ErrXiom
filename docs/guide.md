# ErrXiom guide

“Number too large to fit in target type” tells a Rust developer why parsing failed.
Someone starting a server needs to know which setting to change and which values work.
ErrXiom lets you explain both while keeping the original error available for recovery.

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
use errxiom::Diagnose;
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error, Diagnose)]
#[category("CLI")]
enum CliError {
    #[code(1)]
    #[error("Invalid port: {0}")]
    #[failure("Could not set the server port")]
    #[reason("The port must be a whole number between 0 and 65535.")]
    #[solution("Try a port such as 8080.")]
    #[details("Invalid port: {0}")]
    InvalidPort(#[from] ParseIntError),
}

fn main() {
    if let Err(source) = "70000".parse::<u16>() {
        let error = CliError::from(source);
        eprintln!("{}", error.diagnose());
    }
}
```

You can also read individual fields with `error.failure()`, `error.reason()`,
`error.solution()` and `error.details()`. Use `error.code()` for the category and ID.
These methods return the underlying values even when hidden in the output.

### Add context at the command boundary

Keep the derive and override only the messages that depend on the command.
For example, when importing settings from a file, include the line number.

```rust
let line = 12;
let report = error.diagnose()
    .failure("Could not import server settings")
    .reason(format!("Invalid port on line {line}."))
    .solution("Set the port to 8080 and retry.")
    .details("Expected a u16");
eprintln!("{report}");
```

Calling `.failure()`, `.reason()`, `.solution()` or `.details()` replaces the
corresponding message on this report. The original error keeps its messages.
Calling `error.diagnose()` again gives you a fresh report.

### Detail visibility

**Technical details are hidden by default.** In the example above,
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

`errxiom::configure().verbose(true).apply()` enables details process-wide. An explicit
`.verbose(false)` on a report takes priority over that default,
`{report:#}` and verbose exports. The message remains available in
`report.details`. If no message was supplied, the section stays absent.

### Field visibility

Use `configure()` to set process defaults or change individual fields on a report.

```rust
errxiom::configure().reason_visible(false).apply();

let brief = error.diagnose().hide_all().code_visible(true).failure_visible(true);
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

Plain text and `.compact()` are built in. Enable `color` for `.colored()` or the matching
feature for JSON, CSV, TOML, TOON or XML. For example, `json` enables `.to_json()?`.
See the [format examples](../examples/formats.rs) or run `cargo doc --all-features --no-deps --open`.
