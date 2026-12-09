# Module architecture

The product is a Cargo workspace. Native tools check these rules: Cargo,
rustc and clippy lints, and `cargo-deny`. If you change a rule, change its
config and this file together.

## Modules

- A module is one business capability. Name it with the business term, in
  lowercase kebab-case, such as `order-book`.
- Put every crate directly in `crates/`. Name the folder the same as the
  crate.
- Put each app in `apps/<name>`. An app is a composition root: it builds
  the adapters, gives them to the use cases and runs them.

## Crates of a module

| Crate | What it holds | It can use |
| --- | --- | --- |
| `<module>-contract` | Data types and traits that other modules use | Other contracts |
| `<module>` | Domain and use cases, with no I/O | Its own contract, other contracts |
| `<module>-adapters` | Trait implementations, with all I/O | Its own module and contract, other contracts |

- Give every module a contract crate and a `<module>` crate.
- If a module has I/O, add an adapters crate.
- Add another crate only if it needs a different set of dependencies.
- Only an app can use an adapters crate.
- Only the module's own adapters crate and the apps can use `<module>`.

## Boundaries

- A crate can use only the crates in its `Cargo.toml`.
- Make items `pub(crate)` unless another crate uses them. The
  `unreachable_pub` lint finds a `pub` item that no other crate can reach.
- Put a trait at a crate boundary as `dyn Trait`, not as a generic. Generic
  code compiles again in every crate that uses it.
- Write each mapping between two crates' types as a function. The orphan
  rule rejects a `From` impl between two types from other crates.
- Keep `serde` derives and wire types in adapters crates.

## Pure crates

A contract crate and a `<module>` crate are pure: they have no I/O.

- The root `clippy.toml` bans file, network, process, environment, thread
  and clock calls. Get these through a trait that an adapter implements.
- An adapters crate and an app do I/O. Give each one its own `clippy.toml`:
  a copy of `apps/app/clippy.toml`.
- Do not add a `build.rs`.

## Add a module

1. If `members` in the root `Cargo.toml` has no `"crates/*"`, add it.
2. Create the crates. In each `Cargo.toml`, take `version`, `edition`,
   `rust-version` and `publish` from the workspace, and set
   `[lints] workspace = true`.
3. Copy `apps/app/clippy.toml` into the adapters crate.
4. In `deny.toml`, add a `[bans] deny` entry for `<module>`. Its
   `wrappers` are the module's adapters crate and each app that uses it.
5. Add a `[bans] deny` entry for `<module>-adapters` with the apps as its
   `wrappers`.

`cargo-deny` fails if a crate in `wrappers` does not depend on the banned
crate. Keep each `wrappers` list equal to the real dependents.

## External crates

- If an external crate does I/O, such as `tokio` or `reqwest`, add a
  `[bans] deny` entry for it. List the adapters crates and apps that use it
  as its `wrappers`.
- The `deny.toml` policy applies to every crate: licenses, advisories, one
  version of each crate, and crates.io as the only source.

## Tests

- Put unit tests in a `#[cfg(test)] mod tests` in the same file.
- Put the integration tests of a crate in one binary,
  `tests/it/main.rs`, with one module for each topic. Each file directly in
  `tests/` is its own binary and links on its own.
- Keep `main.rs` of an app to one call into its library, such as
  `app::run()`. The coverage gate does not measure `main.rs`.

## Rules that no tool checks

When you add a crate, check these rules yourself:

- The crate is in the right place in the table above, by its name.
- The `wrappers` lists in `deny.toml` match the dependencies.
- An adapters crate or app has its own `clippy.toml`.
