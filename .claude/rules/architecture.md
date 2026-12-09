# Module architecture

`cargo-strata` enforces these rules from `strata.toml`
(`mise run check:arch`). If you change a rule, change `strata.toml` and
this file together.

## Modules

- A module is one business capability. Name it with the business term, in
  lowercase kebab-case, such as `order-book`.
- A module is a set of layer crates at `crates/<module>/<layer>`.
- Name each layer package `<module>-<layer>`, such as `order-book-domain`.

Each layer is its own crate. A crate can use only the crates in its
`Cargo.toml`, so the compiler stops a wrong import.

## Layers

| Layer | What it holds | Workspace crates it can use |
| --- | --- | --- |
| `contract` | The public contract for other modules: traits, data types and errors | The `contract` of other modules |
| `domain` | Entities, value objects and business rules, with no I/O | None |
| `application` | Use cases that implement the contract, and port traits | Its own `domain` and `contract`, and the `contract` of other modules |
| `adapters` | Port implementations and inbound entry points, with all I/O | Its own `application`, `domain`, `contract` and `integration`, and the `contract` of other modules |
| `integration` | The external contract: versioned wire types for outside systems | None |

- Give every module a `contract`, a `domain` and an `application` crate.
- If a module has I/O, add an `adapters` crate.
- If an outside system uses the module, add an `integration` crate.
- A port is a trait in `application` for one outside resource, such as
  storage or a clock. An adapter implements it.

## Apps

- An app is a composition root at `apps/<name>`.
- An app builds the adapters, gives them to the use cases and runs the
  binary.
- An app can use every layer except `domain`.
- No crate can depend on an app.

## Contracts

- Other modules see only the `contract` crate. Keep it small.
- Keep the inner modules of a contract crate private (`mod`, not
  `pub mod`). Re-export the contract items at the crate root with `pub use`.
- Do not expose domain types in a contract. Map them in `application`.
- Write each mapping between layers as a function. The orphan rule rejects
  a `From` impl between two types from other crates.
- A module calls another module only through a trait in that module's
  contract. The app gives it the implementation.
- Keep wire types in `integration` free of business rules. Map them to the
  contract in `adapters`.

## External crates

- `contract`, `domain`, `application` and `integration` can use only the
  external crates in their `external_allow` list in `strata.toml`.
- If a pure layer needs a new external crate, add it to that list. The list
  is part of the harness.
- `adapters` and apps can use any external crate.

## Pure layers

`contract`, `domain`, `application` and `integration` are the pure layers.
They have no I/O.

- Start each `src/lib.rs` with `#![forbid(unsafe_code)]`.
- Do not use `std::fs`, `std::io`, `std::net`, `std::process`, `std::env`,
  `std::thread`, `SystemTime::now` or `Instant::now`.
- Do not add a `build.rs`.
- Dev-dependencies follow the layer table too. Test a use case with a real
  adapter in `adapters` or in an app.

## Rules that no tool checks

When you add a crate, check these rules yourself:

- The package name is `<module>-<layer>` for its folder
  `crates/<module>/<layer>`.
- Every module has a `contract`, a `domain` and an `application` crate.
- The I/O rule sees only full paths: it finds `std::fs::read`, but not
  `use std::{fs}`.

## First crates

- With the first module, create the root `Cargo.toml` as a virtual
  workspace with `members = ["crates/*/*"]`.
- Cargo rejects a `members` glob that matches no crate. With the first app,
  add `"apps/*"` to `members`.
- When every layer and an app have a crate, set `allow_unknown_names` in
  `strata.toml` to `false`.
