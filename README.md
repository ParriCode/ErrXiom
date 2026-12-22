# ErrXiom

[![Rust CI](https://github.com/ParriCode/ErrXiom/actions/workflows/ci.yml/badge.svg)](https://github.com/ParriCode/ErrXiom/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/license-0BSD-blue)


ErrXiom turns Rust errors into diagnostics that explain **what failed**,
**why it failed**, and **how to fix it**.

```text
ERROR [MATH-001] Could not divide

  Reason
    Cannot divide by zero.

  Solution
    Use a non-zero divisor.
```

Run `cargo run --quiet --example basic` from this checkout to compare the
original error, normal output, verbose output and a code-only message.

## Why ErrXiom?

Use ErrXiom when a CLI user needs a next step or an AI agent needs a stable
error code. For example, an agent can use `MATH-001` to ask for a different
divisor before retrying, even if you change the wording of the message.

ErrXiom is designed to work alongside `thiserror` in your application's error
chain. Use `#[derive(Debug, thiserror::Error, errxiom::Diagnose)]` on the same
enum to keep your error messages and sources while adding recovery advice
and structured output.

## Quick start

From your Rust project directory, add [ErrXiom](https://crates.io/crates/errxiom) with Cargo.

```sh
cargo add errxiom
```

Copy this into `src/main.rs` and run `cargo run` to print the message above.

```rust
use errxiom::Diagnose;
use std::fmt;

#[derive(Debug, Diagnose)]
#[category("MATH")]
enum MathError {
    #[code(1)]
    #[failure("Could not divide")]
    #[reason("Cannot divide by zero.")]
    #[solution("Use a non-zero divisor.")]
    #[details("Operation: {a} / {b}")]
    DivisionByZero { a: i32, b: i32 },
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "division by zero")
    }
}

impl std::error::Error for MathError {}

fn divide(a: i32, b: i32) -> Result<i32, MathError> {
    if b == 0 {
        return Err(MathError::DivisionByZero { a, b });
    }
    Ok(a / b)
}

fn main() {
    if let Err(error) = divide(10, 0) {
        eprintln!("{}", error.diagnose());
    }
}
```

All ErrXiom attributes are optional. Choose a category for the enum and
a numeric code for each variant independently. Omitted IDs stay absent.

| Enum attribute | Variant attribute | Header |
| --- | --- | --- |
| `#[category("MATH")]` | `#[code(1)]` | `ERROR [MATH-001]` |
| `#[category("MATH")]` | — | `ERROR [MATH]` |
| — | `#[code(1)]` | `ERROR [001]` |
| — | — | `ERROR` |

Guidance works with any header. Only interpolate values safe to share.

## Customize a message

Use `.failure(...)`, `.reason(...)`, `.solution(...)` and `.details(...)` on a
diagnosis to add or replace messages without changing the original error.

```rust
let report = error.diagnose()
    .reason("The number of items is zero.")
    .solution("Add at least one item before calculating the average.")
    .verbose(false);
eprintln!("{report}");
```

## Choose which fields to show

By default, ErrXiom shows every supplied field except technical details.
Set process defaults once at startup or override them on a single diagnosis.

```rust
errxiom::configure().reason_visible(false).solution_visible(false).apply();

let brief = error.diagnose().hide_all().code_visible(true).failure_visible(true);
eprintln!("{brief}"); // ERROR [001] Could not divide
```

Both levels support `category_visible`, `code_visible` (numeric ID), `failure_visible`,
`reason_visible`, `solution_visible`, `verbose`, `hide_all()` and `show_all()`.
Each setting affects
text and structured output. See [field visibility](docs/guide.md#field-visibility).

### Logging

If your logger already prints the severity, hide the `ERROR` prefix.

```rust
tracing::error!("{}", error.diagnose().error_label_visible(false).compact());
```

Use `errxiom::configure().error_label_visible(false).apply();` to set the
process default. A diagnosis can override it. The label is independent of
`show_all()` and `hide_all()` and only affects text output.

## Technical details

The quick start uses `#[details("Operation: {a} / {b}")]` to show the operands
when verbose output is enabled.

```rust
// Globally
errxiom::configure().verbose(true).apply();

// Or per diagnosis
eprintln!("{}", error.diagnose().verbose(true));
```

> On servers, set global defaults once at startup. Changing them during a
> request can affect other requests. Use `.verbose(enabled)` per diagnosis.

```text
  Technical details
    Operation: 10 / 0
```

See [detail visibility](docs/guide.md#detail-visibility).

## Choose an output

| Use case | Rust expression | Cargo feature |
| --- | --- | --- |
| Standard CLI error | `eprintln!("{diagnosis}")` | Built in |
| Include technical details you supplied | `eprintln!("{diagnosis:#}")` | Built in |
| One line per error | `eprintln!("{}", diagnosis.compact())` | Built in |
| ANSI terminal | `eprintln!("{}", diagnosis.colored())` | `color` |
| Machine-readable output | `diagnosis.to_json()?` | `json` |

Your application decides where to write the result. For a CLI that pipes
data to another command, send diagnostics to stderr and keep stdout for data.

### Structured output for agents

Enable the `toon` feature and call `error.diagnose().to_toon()?` to get
the same division error as TOON. An agent can read `code` and `solution`
directly. Hidden details appear as `null`.

```text
code: MATH-001
category: MATH
id: 1
failure: Could not divide
reason: Cannot divide by zero.
solution: Use a non-zero divisor.
details: null
```

<details>
<summary>Show the same diagnosis as JSON</summary>

Enable the `json` feature and call `error.diagnose().to_json()?`.

```json
{
  "code": "MATH-001",
  "category": "MATH",
  "id": 1,
  "failure": "Could not divide",
  "reason": "Cannot divide by zero.",
  "solution": "Use a non-zero divisor.",
  "details": null
}
```

</details>

## Documentation

- [Forward a wrapped error with `#[diagnose(transparent)]`](docs/guide.md#forward-a-wrapped-error)
- [Fix common compile errors](docs/guide.md#common-compile-errors)
- [How ErrXiom works and UML class diagram](docs/guide.md#how-it-works)
- [Define error codes and interpolate fields](docs/guide.md#attribute-reference)
- [Customize a diagnosis for a command](docs/guide.md#add-context-at-the-command-boundary)
- [Compare text, JSON, CSV, TOML, TOON and XML](docs/guide.md#output-formats)
- [Run the format examples](examples/formats.rs) with `cargo run --example formats --all-features`.
- Build the API reference locally with `cargo doc --all-features --no-deps --open`.

## Author and license

Jose Luis Parrilla Fuentes <theparri@protonmail.com>

ErrXiom and errxiom-derive are licensed under the [BSD Zero Clause License](LICENSE).
