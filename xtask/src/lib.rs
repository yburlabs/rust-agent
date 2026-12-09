//! Repository tooling, run with `cargo xtask <task>`.
//!
//! - `arch` checks the module architecture of the workspace.
//! - `new-module <name>` writes the layer crates of a new module.

pub mod arch;
pub mod scaffold;
