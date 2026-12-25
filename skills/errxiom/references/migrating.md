# Migrate to ErrXiom

## Order of work

1. List the behavior that depends on errors: exit and HTTP statuses, retries,
   `downcast_ref` and any `contains("...")` on a message. Cover it with tests.
2. Define one enum per domain, with one code per distinct outcome.
3. Convert the functions where failures start, then move up. Keep callers unchanged.
4. Replace text checks and downcasts with `*_CODE` constants.
5. Convert the boundary last and remove the old dependency.

## From anyhow

| anyhow | ErrXiom |
| --- | --- |
| `anyhow::Result<T>` | `errxiom::Result<T>` |
| `bail!("...")` | `return Err(entry.diagnose());` |
| `ensure!(ok, "...")` | `if !ok { return Err(entry.diagnose()); }` |
| `.context("...")` | `.context_as(entry, "...")` or `.context_by(classify, "...")` |
| `.with_context(\|\| format!(...))` | The same with `lfmt!(...)` |
| `option.context("...")` | `.ok_or(entry).diagnose()` |
| `error.downcast_ref::<E>()` | `*diagnosis.code == E::VARIANT_CODE` |

Replacing `.context()` with ErrXiom's own `.context()` compiles but gives no code
or advice. Use it only while migrating, or above a function that already
returns a diagnosis.

`Diagnosis` implements `std::error::Error`, so unconverted callers can keep
using `?` and still read the code:

```rust
fn legacy_start(input: &str) -> anyhow::Result<u16> {
    Ok(parse_port(input, 1)?)
}

fn is_invalid_port(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<errxiom::Diagnosis>()
        .is_some_and(|d| *d.code == ConfigError::INVALID_PORT_CODE)
}
```

The other direction doesn't work: `anyhow::Error` does not implement `Error`, so
`ResultExt` is not available on `anyhow::Result`. That is why you start at the
bottom. For the same reason, convert `Box<dyn Error>` at its origin.

Both crates have a `.context()` trait method. Import only one of the traits per module.

## When code needs the original error

A diagnosis has no typed cause or `source()` chain. If only the kind of failure
matters, give it a code. If its data matters, act before converting:

```rust
#[derive(Debug, Error, Diagnose)]
#[category("SYNC")]
enum SyncError {
    #[code(1)]
    #[error("rate limited")]
    #[failure("Could not synchronize")]
    #[reason("The service is receiving too many requests.")]
    #[solution("Wait {seconds} seconds and retry.")]
    RateLimited { seconds: u64 },
}

fn sync_with_retry(
    mut sync: impl FnMut() -> Result<(), SyncError>,
    wait: impl Fn(u64),
) -> errxiom::Result<()> {
    if let Err(SyncError::RateLimited { seconds }) = sync() {
        wait(seconds);
        return sync().diagnose();
    }
    Ok(())
}
```

## From plain thiserror

Keep the enum and its `#[error]` texts. Add `Diagnose`, a category, codes and
messages, then split any variant that covers several fixes. `#[from]` and
`#[source]` still work. Mark a variant transparent only if its inner error also
implements `Diagnose`.

## From message matching

Text checks usually mean one code covers several cases. If the server and the
client both test for `"must have three letters"`, create a variant for it, map
its constant to a status and let the client translate the code. Then the wording
can change without breaking anything.
