# ErrXiom guide

Few things are more appreciated—or show more care for the user—than good error handling. Giving users concise, high-quality errors, and above all what we all actually care about: how to fix them.

Yet when it comes to implementing this kind of error handling, it often feels heavy and cumbersome, and frequently demands architectures and design patterns built specifically for that problem.

That is the reason this library exists: to provide a simple way to build good error handling for your users.

- [Quick tour](#quick-tour)
- [How to...](#how-to)
- [Visibility and privacy](#visibility-and-privacy)
- [Reference](#reference)
- [Compile errors](#compile-errors)
- [Best practices](#best-practices)

## Quick tour

This CLI accepts a server port. From the repository root, run the [complete example](../examples/example-03.rs):

```sh
cargo run --quiet --example example-03 -- 70000   # shows recovery advice
cargo run --quiet --example example-03 -- 8080    # succeeds
```

To use it in your own project, [install ErrXiom](../README.md#quick-start), run `cargo add thiserror` and copy this into `src/main.rs`:

```rust
use errxiom::{Diagnose, ResultExt};
use std::{env, process::ExitCode};
use thiserror::Error;

// Define the guidance once. The derive also generates CliError::InvalidPort.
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
    // Keep valid ports unchanged. Give every parsing failure the same advice.
    input.parse().diagnose_as(CliError::InvalidPort)
}

fn main() -> ExitCode {
    // Decide how much to show once, at the CLI boundary.
    let args: Vec<_> = env::args().skip(1).collect();
    let verbose = args.iter().any(|a| a == "-v" || a == "--verbose");
    let input = args
        .iter()
        .find(|a| *a != "-v" && *a != "--verbose")
        .map_or("8080", String::as_str);
    match parse_port(input) {
        Ok(port) => {
            println!("Selected port {port}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            // Keep stdout available for successful results.
            eprintln!("{}", error.verbose(verbose));
            ExitCode::FAILURE
        }
    }
}
```

With `70000`, it prints this to stderr and exits with status 1:

```text
ERROR [CLI-001] Could not set the server port

  Reason
    The port must be a whole number between 0 and 65535.

  Solution
    Try a port such as 8080.
```

Add `--verbose` to also see why Rust rejected the number.

What happens here:

1. **Define** one variant for each situation that needs different advice. `70000` and `abc` need the same fix, so they share one.
2. **Describe** it: `failure` is the action, `reason` the constraint, `solution` the next step. `#[error(...)]` is still the Rust error text.
3. **Convert** the failure with `.diagnose_as()` (import `ResultExt`). Successful values pass through, so `?` keeps working.
4. **Display** it at the boundary, on stderr.

## How to...

### Include a value in a message

Give the variant a field. Add this inside `CliError`:

```rust
#[code(2)]
#[error("Invalid port on line {line}")]
#[failure("Could not import server settings")]
#[reason("The port on line {line} is invalid.")]
#[solution("Replace it with a number between 0 and 65535.")]
InvalidPortAt { line: usize },
```

Construct it with `CliError::InvalidPortAt { line: 12 }`. Use `{name}` for named fields, `{0}` for tuple fields and `{{` or `}}` for literal braces. Referenced fields must implement `Display`. Only include values safe to show.

### Choose a method

Start with the first two. They cover most code:

| Method | Use it when |
| --- | --- |
| `.diagnose()` | The error implements `Diagnose` and already has the right guidance. |
| `.context_as(entry, action)` | The error comes from another library, or your caller needs a different first line. |

Add these when you need them:

| Method | Use it when |
| --- | --- |
| `.context(action)` | You already have a diagnosis and only want to change its first line. |
| `.diagnose_as(entry)` | You want the entry exactly as it is, including its first line. |

And these when the advice depends on what failed:

| Method | Use it when |
| --- | --- |
| `.context_by(select, action)` | The original error decides the entry, and you set the first line. |
| `.diagnose_by(select)` | The original error decides the entry. |

> **Don't call `.context()` directly on a typed error.** It drops the error's code and advice. Write `.diagnose().context("...")`.

- `entry` is a value implementing `Diagnose`, such as `CliError::InvalidPort`.
- `select` is an `FnOnce(&E) -> D` where `D: Diagnose`. It runs only on failure.
- `action` becomes the `failure` message: a string literal, `String`, `Cow<'static, str>` or `lfmt!`.

These methods come from `ResultExt`, which turns `Result<T, E>` into `errxiom::Result<T>` (an alias for `Result<T, Diagnosis>`). `E` must implement `std::error::Error + 'static`.

The original error is classified, its text is captured together with the text of its causes, and then it is dropped. To keep it, call `error.diagnose()` on a typed error: it borrows it and returns an owned diagnosis.

### Change the first line

Suppose the port now comes from a configuration file. Keep the range and solution, but say which setting failed:

```rust
fn parse_setting(input: &str, line: usize) -> errxiom::Result<u16> {
    input.parse().context_as(
        CliError::InvalidPort,
        errxiom::lfmt!("Could not read the port on line {line}"),
    )
}
```

`lfmt!` works like `format!` but evaluates only on failure. `.context_as()` and `.context_by()` also skip formatting the `failure` they replace.

On a raw error, `.context("Could not load settings")` gives just that action and a source snapshot. On an existing diagnosis, it changes only the action. Reclassifying with `.diagnose_as()` or `.diagnose_by()` keeps the previous visibility settings and source but replaces the code, so avoid it when a caller [matches on that code](#recognize-a-code).

### Select guidance from the error

Use a selector when one operation can fail for different reasons:

```rust
use std::io::{self, ErrorKind};

fn classify_io(error: &io::Error) -> IoError {
    match error.kind() {
        ErrorKind::NotFound => IoError::Missing,
        ErrorKind::PermissionDenied => IoError::Denied,
        ErrorKind::NotADirectory => IoError::NotDirectory,
        _ => IoError::Other,
    }
}

let cwd = std::env::current_dir().diagnose_by(classify_io)?;
let root = std::fs::canonicalize(cwd.join(name))
    .context_by(classify_io, errxiom::lfmt!("Could not locate {name}"))?;
```

The full enum and CLI are in [example 04](../examples/example-04.rs).

Classify I/O errors by both operation and `ErrorKind`. For `NotFound`, suggest checking the directory path when locating a directory, or the executable and PATH when launching a tool. For `PermissionDenied`, suggest checking access rights. Give general advice otherwise, keep raw stderr private and only interpolate names safe to show.

### Edit a diagnosis

Calling `.failure()`, `.reason()`, `.solution()` or `.details()` replaces that message. Clone first if you need both versions.

```rust
let line = 12;
let report = error
    .failure("Could not import server settings")
    .reason(format!("Invalid port on line {line}."))
    .solution("Set the port to 8080 and retry.")
    .details("Expected a u16");
eprintln!("{report}");
```

### Choose an output format

`eprintln!("{error}")` prints the multiline view. Use `error.compact()` for one line, or `error.colored()` with the `color` feature.

For JSON, enable the `json` feature and call `error.to_json()?` or `error.to_json_verbose()?`.

The output includes `source_type` and `source_message` after `details`. Hidden or missing values become `null`.

Compare the formats with [example 05](../examples/example-05.rs):

```sh
cargo run --all-features --example example-05 -- -v
```

### Use another format

Enable the `serde` feature, add the serializer you want to your own project and pass it a view:

```rust,ignore
let text = toml::to_string(&error.public_view())?;
```

This also replaces the `to_csv`, `to_toml`, `to_toon` and `to_xml` methods and their features, which ErrXiom no longer includes. Where you called a `to_*_verbose` method, pass `error.verbose_view()` instead. If the output depends on a flag, use `error.verbose(flag).verbose_view()`.

The serializer decides how to write missing values and which characters it accepts. XML 1.0 can't represent some control characters, so check the text first if it might contain them.

### Return a diagnosis from a web handler

Enable the `serde` feature to pass a diagnosis to any Serde consumer, such as the JSON types in Axum, Actix or Rocket:

| Method | Details and source |
| --- | --- |
| `error.public_view()` | Never included, even after `.verbose(true)` or `.show_all()`. |
| `error.verbose_view()` | Included unless explicitly hidden. Only for trusted consumers. |

Both use the same fields as `to_json()` and respect the other visibility settings. They don't sanitize `failure`, `reason` or `solution`, so only interpolate values safe to show.

In Axum, return your enum from the handlers and choose the status with a `match` that has no `_` arm. A new variant then won't compile until you give it a status:

```rust,ignore
use axum::{Json, http::StatusCode, response::{IntoResponse, Response}};
use errxiom::Diagnose;

#[derive(Debug, thiserror::Error, Diagnose)]
#[category("API")]
enum ApiError {
    #[error("no active session")]
    #[code(1)]
    #[failure("You need to sign in")]
    #[solution("Sign in and try again.")]
    SessionRequired,

    #[error("note {0} not found")]
    #[code(2)]
    #[failure("Could not find the note")]
    #[solution("Check the address.")]
    NoteNotFound(u32),

    #[error("could not read the notes")]
    #[code(3)]
    #[failure("Could not complete the request")]
    #[solution("Try again later.")]
    Storage(#[from] std::io::Error),
}

impl ApiError {
    fn status(&self) -> StatusCode {
        match self {
            Self::SessionRequired => StatusCode::UNAUTHORIZED,
            Self::NoteNotFound(_) => StatusCode::NOT_FOUND,
            Self::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        let diagnosis = self.diagnose();
        (status, Json(diagnosis.public_view())).into_response()
    }
}
```

Handlers return `Result<T, ApiError>`. To combine several enums, [forward them](#forward-a-wrapped-error) from `ApiError` and match on the inner enum too.

If you only have a `Diagnosis`, the enum is gone. Match on [its code](#recognize-a-code) instead:

```rust,ignore
let status = match *diagnosis.code {
    ApiError::SESSION_REQUIRED_CODE => StatusCode::UNAUTHORIZED,
    ApiError::NOTE_NOT_FOUND_CODE => StatusCode::NOT_FOUND,
    _ => StatusCode::INTERNAL_SERVER_ERROR,
};
```

Here the compiler can't tell you about a missing code, so `_` hides any you forget.

### Log a diagnosis

`Diagnosis` works with `tracing` without an extra feature. Log the full diagnosis internally and send only `public_view()` to clients:

```rust,ignore
tracing::error!(
    code = %diagnosis.code,
    failure = diagnosis.failure.as_deref(),
    details = diagnosis.detail_text(),
    source = diagnosis.captured_source().map(|s| s.message.as_str()),
);
```

Reading fields directly ignores visibility settings. Leave out `details` and `source` if they might contain secrets.

`result.diagnose()` captures the original error and its causes, but `error.diagnose()` doesn't, because you still have the error. Log that error directly. `tracing-subscriber` prints its causes too:

```rust,ignore
tracing::error!(
    code = %error.code(),
    error = &error as &dyn std::error::Error,
);
```

Other subscribers may print only the first message. In that case, follow `error.source()` yourself.

### Forward a wrapped error

Use `#[diagnose(transparent)]` when a variant wraps an error that already implements `Diagnose`:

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

`AppError::Cli` keeps the inner code, messages and visibility. Only `MissingConfig` uses `APP`.

Rules:

- On the enum, the attribute makes variants delegate by default. A variant with its own code or message is defined entirely locally. The enum category alone does not disable delegation.
- To delegate a single variant, put the attribute on that variant.
- A transparent variant needs exactly one field (named or not) implementing `Diagnose`, and cannot declare its own `code`.
- With the attribute on the variant, you can override `failure`, `reason`, `solution` or `details`, for example `#[reason("Could not read {source}")]` when the field is named `source`. Everything else comes from the inner report.

## Visibility and privacy

Technical details and the captured source are **hidden by default**. `details` is your fixed explanation; the source is what Rust reported for this particular failure.

```rust
eprintln!("{error}");    // Normal output.
eprintln!("{error:#}");  // Details and source, for this print only.
let public = error.verbose(true).source_visible(false);
eprintln!("{public}");   // Details, without the source.
```

`.verbose(enabled)` sets both; `.source_visible(enabled)` only the source. The last explicit setting for each wins, even over `{:#}` or verbose exports. There is no process-wide setting, so servers can decide per request.

For finer control, start with `.hide_all()` or `.show_all()` (which includes the source) and toggle fields:

```rust
let brief = error.hide_all().code_visible(true).failure_visible(true);
eprintln!("{brief}"); // ERROR [001] Could not set the server port
```

The other toggles are `.category_visible()`, `.reason_visible()` and `.solution_visible()`. The `ERROR` label is not affected by the presets; hide it with `.error_label_visible(false)`, for example when your logger already prints a severity.

`.captured_source()` and `.detail_text()` borrow the source and details regardless of visibility. The source is a text snapshot and cannot be downcast. It holds the type name and the `Display` output of the error and its causes, such as `request failed: connect error: dns error`. A cause that the text already ends with is not repeated.

> **Privacy:** hidden is not removed. `{:?}`, `dbg!` and returning `Err(diagnosis)` from `main` use `Debug`, which can reveal details and source even in release builds. Print with `eprintln!("{error}")` and return `ExitCode::FAILURE`. If the source might contain credentials, don't capture it: `.map_err(|_| CliError::InvalidPort.diagnose())`.

## Reference

### Attributes

All are optional. `category` goes on the enum; the rest go on variants.

| Attribute | Value | Purpose |
| --- | --- | --- |
| `category` | Nonblank string without control characters | Groups errors, e.g. `CLI`. |
| `code` | `u16`, unique within the enum | Identifies the failure. |
| `failure` | Message | The action that failed. |
| `reason` | Message | Why it failed. |
| `solution` | Message | What the user can try. |
| `details` | Message | Technical explanation for verbose output. |

### Codes and constants

```rust
let error = CliError::InvalidPort;
assert_eq!(error.code().to_string(), "CLI-001");
assert_eq!(error.failure().as_deref(), Some("Could not set the server port"));
```

Printed codes use a hyphen and at least three digits. If you omit the category or the code, the other still shows; omit both and the header is plain `ERROR`.

Older code may use `CliError::CLI_001`, an alias of `CliError::InvalidPort`. The derive still generates one for each coded variant without fields, so the category of those enums must be valid in a Rust constant name. Prefer the variant: it says what happened and also works with fields.

### Recognize a code

Once an error becomes a `Diagnosis`, its original type is gone but `diagnosis.code` remains. Every variant with its own `#[code]` also gets an `ErrorCode` constant named after the variant, even if it has fields or no category:

```rust
let exit_status = match *diagnosis.code {
    CliError::INVALID_PORT_CODE => 2,
    CliError::INVALID_PORT_AT_CODE => 3,
    _ => 1,
};
```

| Name | Type | Use it to |
| --- | --- | --- |
| `CliError::InvalidPort` | `CliError` | Create a diagnosis. |
| `CliError::INVALID_PORT_CODE` | `ErrorCode` | Recognize one later. |

- Changing the number keeps the constant's name. Renaming the variant renames the constant, but not the printed code.
- Acronyms stay together: `HTTPError` gives `HTTP_ERROR_CODE`. The derive rejects names that collide.
- Transparent variants keep the inner code, so match on the inner enum's constant.
- Codes are equal when category and number are equal, even across enums. Use a different category for each enum.

`ErrorCode` is `Copy` and also works with `==`, sorting, `HashMap` and `HashSet`.

#### List every code

`CODES` contains the enum's own codes, for example to check that each one has a translation:

```rust
for code in CliError::CODES {
    println!("{code}"); // CLI-001, then CLI-002.
}
```

It follows the declaration order and is empty if the enum defines no codes. Transparent variants are left out, because their codes belong to the inner enum. To cover a whole application, join the lists of each enum.

The derive reserves the name `CODES`, so an enum can't have a variant or its own constant called that.

## Compile errors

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

Give `Second` a unique code, such as `#[code(2)]`.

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

Use `{name}` to match the field on this variant. A raw identifier such as
`r#type` accepts both `{type}` and `{r#type}`. The derive reports independent
message and variant errors together so you can fix them in one pass.

### Other errors

| Problem | Fix |
| --- | --- |
| Misplaced attribute | `#[category]` goes on the enum, message and code attributes on variants. |
| Empty or blank message | Omit the attribute. |
| Unsupported format specifier | Use `{value}`, not `{value:?}`. |

## Best practices

- Name the failed action, explain the constraint and suggest a value or command to try.
- Give each enum its own category so codes never repeat across enums.
- Read typed error data and recover before converting. A diagnosis keeps only the original type name and text.
- Keep published codes stable so scripts can rely on them when wording changes.
- Keep secrets out of every field.
- Write diagnostics to stderr so stdout stays free for application data.

<details>
<summary><strong>How it works</strong></summary>

At compile time, the derive validates attributes and generates match arms for each variant. Catalog constants live on the enum, so selecting one needs no runtime lookup.

On failure, `ResultExt` builds an owned `Diagnosis`. Literal guidance can borrow static text, interpolated messages own their strings and technical data is allocated only when present. Renderers borrow the diagnosis and apply its visibility settings without changing it, so you can reuse it for another output.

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

</details>
