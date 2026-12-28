# Render diagnoses at each boundary

These examples continue the enums and `exit_status` from [SKILL.md](../SKILL.md).

## Command line

Read verbosity once in `main`. Results go to stdout, diagnoses to stderr.

```rust
fn run(args: &[String]) -> errxiom::Result<u16> {
    parse_port(args.first().map_or("8080", String::as_str), 1)
}

fn main() -> std::process::ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let verbose = args.iter().any(|a| a == "-v" || a == "--verbose");
    args.retain(|a| a != "-v" && a != "--verbose");
    match run(&args) {
        Ok(port) => {
            println!("{port}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            let status = exit_status(&error);
            eprintln!("{}", error.verbose(verbose));
            status.into()
        }
    }
}
```

With the `color` feature, use `error.colored()` only when stderr is a terminal
(`std::io::IsTerminal`).

When a supervisor such as systemd reacts to the exit status, test the status of
the real binary too.

## HTTP

Enable `serde`. Put the status, the log and the public body in one place, so
handlers only use `?`. This is Axum:

```rust
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug, Error, Diagnose)]
#[error(transparent)]
#[diagnose(transparent)]
enum ApiError {
    Config(#[from] ConfigError),
    File(#[from] FileError),
}

impl ApiError {
    // No `_` arm: a new variant doesn't compile until it has a status.
    fn status(&self) -> StatusCode {
        match self {
            Self::Config(ConfigError::InvalidPort) => StatusCode::BAD_REQUEST,
            Self::Config(ConfigError::MissingOption { .. }) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::File(FileError::Missing) => StatusCode::NOT_FOUND,
            Self::File(FileError::Denied | FileError::Unreadable) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        // Log the typed error while it still has its causes.
        tracing::error!(code = %self.code(), error = &self as &dyn std::error::Error);
        let diagnosis = self.diagnose();
        // The view borrows the diagnosis, so build the response here.
        (status, Json(diagnosis.public_view())).into_response()
    }
}

async fn set_port(input: String) -> Result<String, ApiError> {
    let port: u16 = input.parse().map_err(|_| ConfigError::InvalidPort)?;
    Ok(format!("Port {port}"))
}
```

- If handlers already return `errxiom::Result`, wrap the `Diagnosis` and match on
  `*diagnosis.code`. That needs a `_` arm, which hides forgotten codes.
- `public_view()` omits details and source even after `.verbose(true)`. It does not
  sanitize `failure`, `reason` or `solution`.
- Hidden fields stay in the JSON as `null`, so the schema never changes.
- Don't pass `to_json()` to `Json`. It returns a `String` and would be encoded twice.
- To translate errors, let the client use `code` as the key. Give each case its
  own code so the client never has to read a message.

## Logs

`tracing` needs no extra feature. With a typed error, log the error itself, as
`into_response` does above. `tracing-subscriber` also prints its causes, but other
subscribers may not. With only a `Diagnosis`, log what the client doesn't see:

```rust
fn log(diagnosis: &errxiom::Diagnosis) {
    tracing::error!(
        code = %diagnosis.code,
        failure = diagnosis.failure.as_deref(),
        details = diagnosis.detail_text(),
        source = diagnosis.captured_source().map(|s| s.message.as_str()),
    );
}
```

Reading fields directly ignores visibility settings. The source includes the text of
every cause. Leave out `details` and `source` if they may contain private data. For plain-text logs, use
`{:#}` with `diagnosis.compact()`, which escapes line breaks.

## Scripts and agents

Give machines structured output and a stable code. Enable the `json` feature and
call `d.to_json()?`. It writes one line. Formatted for reading:

```json
{
  "code": "CFG-001",
  "category": "CFG",
  "id": 1,
  "failure": "Could not read the port on line 12",
  "reason": "The port must be a whole number between 0 and 65535.",
  "solution": "Try a port such as 8080.",
  "details": null,
  "source_type": null,
  "source_message": null
}
```

`to_json()` follows the diagnosis settings. `to_json_verbose()` also requests
details and source unless they were explicitly hidden.

For any other format, enable `serde`, add the serializer to the application and
pass it a view, such as `toml::to_string(&d.public_view())?`.
