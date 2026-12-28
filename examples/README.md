# ErrXiom examples

Run these commands from the repository root. Examples 02–04 return exit
status 1 when the input triggers an error.

- [00 · Minimal derive](example-00.rs) prints a single failure message.
  `cargo run --example example-00`
- [01 · Reuse a code](example-01.rs) gives average and speed different actions.
  `cargo run --example example-01`
- [02 · Lazy formatting](example-02.rs) includes operands only when division fails.
  `cargo run --example example-02 -- 10 0 -v`
- [03 · Fixed guidance](example-03.rs) maps a port parsing error to a catalog entry.
  `cargo run --example example-03 -- 70000 --verbose`
- [04 · Dynamic guidance](example-04.rs) selects advice by I/O error kind.
  `cargo run --example example-04 -- .`
- [05 · Output formats](example-05.rs) renders one diagnosis as text, compact, colored and JSON output.
  `cargo run --all-features --example example-05 -- -v`
