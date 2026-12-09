---
name: new-module
description: Add a business module to the Rust workspace, with its layer crates (contract, domain, application, adapters, integration). Use when asked to add, create or scaffold a module, a capability or a bounded context, or when work needs a module that does not exist yet.
---

# New module

The layer rules are in `.claude/rules/architecture.md`.

## Steps

1. Choose the module name from the business term, in lowercase kebab-case.
   If the business has no term for it, ask the user for one.
2. Run `cargo xtask new-module <name>`. It writes the five layer crates in
   `crates/<name>/`.
3. If `members` in the root `Cargo.toml` has no `"crates/*/*"`, add it with
   the `Edit` tool. Only the first module needs this step.
4. Add the dependencies that the code needs, by the table in
   `.claude/rules/architecture.md`.
5. If the module has no I/O, delete `crates/<name>/adapters`.
6. If no outside system uses the module, delete `crates/<name>/integration`.
7. Run `mise run check`.

## First app

If `apps/` does not exist, the first app also needs a `members` entry. Add
`"apps/*"` to `members` in the root `Cargo.toml` with the `Edit` tool.
