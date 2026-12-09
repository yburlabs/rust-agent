---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Rust code

The workspace lints in the root `Cargo.toml` enforce most of these rules.
`mise run check` fails on any warning.

## Errors

- In a library crate, return a `Result` with an error enum. Derive the
  enum with `thiserror`.
- Do not call `unwrap`, `expect` or `panic!` outside tests.
- Write an `# Errors` section in the doc comment of each public function
  that returns a `Result`.

## Types

- Wrap each domain value in a newtype, such as `struct Price(u64)`.
- Check the value in the constructor of the newtype. Keep its field
  private, so every value in the program is valid.
- Make an invalid state impossible to build. Use an enum, not a set of
  flags.

## Code layout

- For a module with children, write `foo.rs` and the `foo/` directory. Do
  not write `mod.rs`.
- Write a doc comment for each public item.
- Do not write `unsafe` code. The workspace forbids it.
- Do not add `#[allow]` or `#[expect]`. If you cannot fix a lint, follow the
  "Done means checked" section of `CLAUDE.md`.

## Tests

- Put unit tests in a `#[cfg(test)] mod tests` block at the end of the file.
- Put tests that use only the public API in the `tests/` directory of the
  crate.
- Test `domain` and `application` with no I/O. Give the use cases fake
  ports.
- Test each adapter against the real resource or a local copy of it.
