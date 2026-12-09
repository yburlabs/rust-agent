---
name: new-module
description: Create the crates of a new business module with `mise run new:module`. Use when the product needs a new business capability, or when asked to add a module, a bounded context or a new crate under crates/. Never create a module crate by hand.
---

# New module

The template in `templates/module` creates the module crates. Do not write
their `Cargo.toml`, `src/lib.rs` or `clippy.toml` by hand.

## When to use it

- Use it for a new business capability that has its own data and rules.
- Do not use it to add code to a module that exists. Add files to that
  module's crates.
- Do not add a crate to a module that exists. Ask the user first, because
  a module has a fixed set of crates.

## Create the module

1. Choose the name: the business term in lowercase kebab-case, such as
   `order-book`.
2. If `members` in the root `Cargo.toml` has no `"crates/*"`, add it.
3. If the module does I/O, run `mise run new:module <name>`.
4. If the module does no I/O, run `mise run new:module <name> --no-io`.
5. In `deny.toml`, add a `[bans] deny` entry for `<name>`, with the
   dependents that the rule allows as its `wrappers`.
6. If the module has an adapters crate, add a `[bans] deny` entry for
   `<name>-adapters`, with the apps that use it as its `wrappers`.
7. Run `mise run check`.

## Add dependencies

- Add a dependency when the code first uses it. The check fails on an
  unused dependency.
- Add a workspace crate with
  `cargo add --package <crate> --path crates/<dependency>`.
- Add an external crate with `cargo add --package <crate> <dependency>`.
- Keep each `wrappers` list in `deny.toml` equal to the real dependents.

## What the checks prove

- Cargo fails on a crate without `[lints] workspace = true`.
- clippy fails on I/O in a pure crate, and on any lint in `Cargo.toml`.
- `cargo-deny` fails if a crate that is not in `wrappers` uses a module
  crate.
- No check proves that the template made a crate. No check finds a missing
  `deny.toml` entry. Follow the steps above.
