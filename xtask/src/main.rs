//! The `cargo xtask` command line.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use cargo_metadata::{DependencyKind, Metadata, MetadataCommand};
use xtask::arch::{self, Dep, DepKind, Layer, Member, Policy};
use xtask::scaffold;

const USAGE: &str = "usage: cargo xtask <task>

tasks:
  arch               check the module architecture of the workspace
  new-module <name>  write the layer crates of a new module";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["arch"] => run_arch(),
        ["new-module", name] => run_new_module(name),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // Nothing is left to report if stderr is closed.
            let _ignored = writeln!(io::stderr(), "{message}");
            ExitCode::FAILURE
        }
    }
}

fn metadata() -> Result<Metadata, String> {
    MetadataCommand::new()
        .no_deps()
        .exec()
        .map_err(|error| format!("cargo metadata failed: {error}"))
}

fn run_arch() -> Result<(), String> {
    let metadata = metadata()?;
    let policy = policy(&metadata)?;
    let packages = metadata.workspace_packages();
    let names: BTreeSet<String> = packages.iter().map(|p| p.name.to_string()).collect();
    let mut members = Vec::new();
    for package in packages {
        let dir = package
            .manifest_path
            .parent()
            .and_then(|dir| dir.strip_prefix(&metadata.workspace_root).ok())
            .ok_or_else(|| format!("`{}` is outside the workspace root", package.name))?;
        let text = fs::read_to_string(&package.manifest_path)
            .map_err(|error| format!("cannot read {}: {error}", package.manifest_path))?;
        let manifest = text
            .parse()
            .map_err(|error| format!("cannot parse {}: {error}", package.manifest_path))?;
        let deps = package
            .dependencies
            .iter()
            .map(|dep| Dep {
                name: dep.name.clone(),
                kind: match dep.kind {
                    DependencyKind::Development => DepKind::Dev,
                    DependencyKind::Build => DepKind::Build,
                    _ => DepKind::Normal,
                },
                member: dep.path.is_some() && names.contains(&dep.name),
                local: dep.path.is_some(),
            })
            .collect();
        members.push(Member {
            name: package.name.to_string(),
            path: dir
                .components()
                .map(|c| c.as_str())
                .collect::<Vec<_>>()
                .join("/"),
            publishable: package.publish.as_ref().is_none_or(|to| !to.is_empty()),
            manifest,
            deps,
        });
    }

    let errors = arch::check(&members, &policy);
    if errors.is_empty() {
        writeln!(
            io::stdout(),
            "architecture: {} crates follow the rules",
            members.len()
        )
        .map_err(|error| error.to_string())?;
        return Ok(());
    }
    let mut report = format!("architecture: {} violations\n", errors.len());
    for error in errors {
        report.push_str("- ");
        report.push_str(&error);
        report.push('\n');
    }
    Err(report)
}

/// Read `[workspace.metadata.architecture]` from the root `Cargo.toml`.
fn policy(metadata: &Metadata) -> Result<Policy, String> {
    let table = &metadata.workspace_metadata["architecture"]["allowed-external"];
    let entries = table.as_object().ok_or(
        "the root Cargo.toml needs a `[workspace.metadata.architecture.allowed-external]` table",
    )?;
    let mut allowed_external = BTreeMap::new();
    for (key, names) in entries {
        let layer =
            Layer::parse(key).ok_or_else(|| format!("allowed-external: `{key}` is not a layer"))?;
        let names = names
            .as_array()
            .ok_or_else(|| format!("allowed-external.{key} must be a list of crate names"))?
            .iter()
            .map(|name| {
                name.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("allowed-external.{key} must hold only strings"))
            })
            .collect::<Result<BTreeSet<_>, _>>()?;
        allowed_external.insert(layer, names);
    }
    Ok(Policy { allowed_external })
}

fn run_new_module(module: &str) -> Result<(), String> {
    // The workspace root is the parent of this crate. `cargo metadata` is
    // not used here: it fails while a members glob matches no crate.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask has no parent directory")?;
    let module_dir = root.join("crates").join(module);
    if module_dir.exists() {
        return Err(format!("{} already exists", module_dir.display()));
    }
    let files = scaffold::module_files(module)?;
    for file in &files {
        write_file(&root.join(&file.path), &file.content)?;
    }
    writeln!(
        io::stdout(),
        "wrote {} files in crates/{module}; add dependencies by the rules in \
         .claude/rules/architecture.md",
        files.len()
    )
    .map_err(|error| error.to_string())
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    }
    fs::write(path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))
}
