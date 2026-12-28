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

## Why ErrXiom?

Give people a next step and agents a stable code like `MATH-001`. If you use
`thiserror`, derive `Diagnose` alongside `thiserror::Error` on the same enum.

## Quick start

Try this branch with `cargo run --example example-02 -- 10 0`.


```sh
cargo add errxiom
```

Copy this into `src/main.rs` and run `cargo run` to print the message above.

```rust
use errxiom::{Diagnose, ResultExt};
use std::{fmt, process::ExitCode};

#[derive(Debug, Diagnose)]
#[category("MATH")]
enum MathError {
    #[code(1)]
    #[failure("Could not divide")]
    #[reason("Cannot divide by zero.")]
    #[solution("Use a non-zero divisor.")]
    DivisionByZero,
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "division by zero")
    }
}

impl std::error::Error for MathError {}

fn divide(a: u32, b: u32) -> Result<u32, MathError> {
    a.checked_div(b).ok_or(MathError::DivisionByZero)
}

fn main() -> ExitCode {
    match divide(10, 0).diagnose() {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
```

## Add context to a Result

When computing an average, keep the same code, reason and solution.
Use `.context_as()` to supply the first line directly.

```rust
fn average(total: u32, count: u32) -> errxiom::Result<u32> {
    divide(total, count)
        .context_as(MathError::DivisionByZero, "Could not calculate the average")
}
```

```text
ERROR [MATH-001] Could not calculate the average
```

For dynamic messages, `.context(errxiom::lfmt!("Could not read {name}"))`
formats the text only on failure. The same works with `.context_as()`.

When recovery depends on the error, use [`.diagnose_by(classify_io)` or
`.context_by(classify_io, "Could not locate the repository")`](docs/guide.md#select-guidance-from-the-error).

> **Privacy:** `ResultExt` captures the original error type and message.
> [Verbose output](docs/guide.md#visibility-and-privacy) can reveal both.
> Rust's `Debug` can print hidden fields even with `.verbose(false)`,
> including when `main` returns `Err`.

## Match on a code

Every variant with its own `#[code]` also gets an `ErrorCode` constant named
after it. Use it to recognize a diagnosis without comparing strings:

```rust
let status = match *diagnosis.code {
    MathError::DIVISION_BY_ZERO_CODE => 400,
    _ => 500,
};
```

`MathError::CODES` lists every code in the enum, for example to check that each
one is translated. See [Recognize a code](docs/guide.md#recognize-a-code) for naming rules.

## Structured output for agents

Enable the `json` feature and call `error.to_json()?` to export the division error
on one line. Formatted for reading:

```json
{
  "code": "MATH-001",
  "category": "MATH",
  "id": 1,
  "failure": "Could not divide",
  "reason": "Cannot divide by zero.",
  "solution": "Use a non-zero divisor.",
  "details": null,
  "source_type": null,
  "source_message": null
}
```

For [other formats](docs/guide.md#use-another-format), enable `serde` and use the
serializer you prefer.

For web APIs, enable `serde` and serialize `error.public_view()`, which never
includes details or the original error. See the
[Axum example](docs/guide.md#return-a-diagnosis-from-a-web-handler).

## Documentation

- [Guide](docs/guide.md)
- [Common compile errors](docs/guide.md#compile-errors)
- [Agent skill](skills/errxiom/SKILL.md) for writing code with ErrXiom
- [Numbered examples and run commands](examples/README.md)

## Contributing

Contributions and feedback are welcome! Feel free to open an issue to report a bug or suggest an improvement, or submit a pull request.

## Author and license

Jose Luis Parrilla Fuentes <theparri@protonmail.com>

ErrXiom and errxiom-derive are licensed under the [BSD Zero Clause License](LICENSE).
