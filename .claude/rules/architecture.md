# Module architecture

`cargo xtask arch` enforces these rules (`xtask/src/arch.rs`). If you change a
rule, change the code and this file together.

## Modules

- A module is one business capability. Name it with the business term, in
  lowercase kebab-case, such as `order-book`.
- A module is a set of layer crates at `crates/<module>/<layer>`.
- Name each layer package `<module>-<layer>`, such as `order-book-domain`.
- To add a module, follow the `new-module` skill.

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

- Every module has `contract`, `domain` and `application`.
- If a module has no I/O or no outside systems, delete its `adapters` or
  `integration` crate.
- A port is a trait in `application` for one outside resource, such as
  storage or a clock. An adapter implements it.

## Apps

- An app is a composition root at `apps/<name>`, with the package name
  `<name>`.
- An app builds the adapters, gives them to the use cases and runs the
  binary.
- An app can use every layer except `domain`.
- No crate can depend on an app or on `xtask`.

## Contracts

- Other modules see only the `contract` crate. Keep it small.
- Do not expose domain types in a contract. Map them in `application`.
- Make each item that is not part of a contract private or `pub(crate)`.
- A module calls another module only through a trait in that module's
  contract. The app gives it the implementation.

## External contract

- Outside systems depend on the `integration` crate. It keeps its own
  `version` and follows semver.
- If you make a breaking change, bump the major version. Before 1.0, bump
  the minor version.
- `check:rust:semver` compares each `integration` crate with the merge
  base of `main`.
- Keep wire types free of business rules. Map them to the contract in
  `adapters`.
- Mark public wire structs and enums `#[non_exhaustive]`, so a new field is
  not a breaking change.

## Dependencies

- Add a workspace crate with a path, such as
  `order-book-contract = { path = "../contract" }`.
- Add an external crate in two steps:
  1. Put its version in `[workspace.dependencies]` of the root
     `Cargo.toml`.
  2. Add `name = { workspace = true }` to the crate.
- `contract`, `domain`, `application` and `integration` can use only the
  external crates in `[workspace.metadata.architecture.allowed-external]`.
  Dev-dependencies are free.
- If a pure layer needs a new external crate, add it to that allowlist.
  The allowlist is part of the harness.
- Each crate sets `[lints]` to `workspace = true` and nothing more.
