//! The architecture check: where each workspace crate lives, what it can
//! depend on, and how its manifest inherits the workspace policy.
//!
//! `.claude/rules/architecture.md` states the same rules for people and
//! agents. Change both together.

use std::collections::{BTreeMap, BTreeSet};

/// The rule file that explains every violation this check reports.
const RULES: &str = ".claude/rules/architecture.md";

/// One layer of a module. Each layer is its own crate, so Cargo enforces
/// the dependency direction at build time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    /// The module's public contract for other modules in this workspace.
    Contract,
    /// Pure business rules: entities, value objects and domain errors.
    Domain,
    /// Use cases. Implements the contract and declares outbound ports.
    Application,
    /// Implementations of the ports and inbound entry points, with I/O.
    Adapters,
    /// The external contract: versioned wire types for outside systems.
    Integration,
}

impl Layer {
    /// Every layer, in dependency order from the inside out.
    pub const ALL: [Self; 5] = [
        Self::Contract,
        Self::Domain,
        Self::Application,
        Self::Adapters,
        Self::Integration,
    ];

    /// The layers that every module must have.
    pub const REQUIRED: [Self; 3] = [Self::Contract, Self::Domain, Self::Application];

    /// The directory name and package name suffix of this layer.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Contract => "contract",
            Self::Domain => "domain",
            Self::Application => "application",
            Self::Adapters => "adapters",
            Self::Integration => "integration",
        }
    }

    /// The layer with this directory name, if one exists.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|layer| layer.name() == name)
    }

    /// The layers of the same module that this layer can depend on.
    const fn own(self) -> &'static [Self] {
        match self {
            Self::Contract | Self::Domain | Self::Integration => &[],
            Self::Application => &[Self::Domain, Self::Contract],
            Self::Adapters => &[
                Self::Application,
                Self::Domain,
                Self::Contract,
                Self::Integration,
            ],
        }
    }

    /// Whether this layer can depend on the contract of another module.
    const fn uses_other_contracts(self) -> bool {
        matches!(self, Self::Contract | Self::Application | Self::Adapters)
    }

    /// Whether only allowlisted external crates can come into this layer.
    const fn is_pure(self) -> bool {
        !matches!(self, Self::Adapters)
    }
}

/// What a workspace crate is. The crate's path decides it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Role {
    /// One layer of one module, at `crates/<module>/<layer>`.
    Layer {
        /// The module name.
        module: String,
        /// The layer.
        layer: Layer,
    },
    /// A composition root that wires modules into a binary, at `apps/<name>`.
    App,
    /// Repository tooling, at `xtask`.
    Tool,
}

/// Find the role of the crate at `path` (relative to the workspace root,
/// with `/` separators) with the package name `package`.
///
/// # Errors
///
/// Returns a message if the path is not a known place for a crate, or if
/// the package name does not match the path.
pub fn classify(path: &str, package: &str) -> Result<Role, String> {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["crates", module, layer_dir] => {
            if !is_valid_name(module) {
                return Err(format!(
                    "`{path}`: module name `{module}` must be lowercase kebab-case"
                ));
            }
            let layer = Layer::parse(layer_dir).ok_or_else(|| {
                let names: Vec<&str> = Layer::ALL.iter().map(|l| l.name()).collect();
                format!(
                    "`{path}`: `{layer_dir}` is not a layer; use one of: {}",
                    names.join(", ")
                )
            })?;
            let expected = format!("{module}-{layer_dir}");
            if package != expected {
                return Err(format!(
                    "`{path}`: package name is `{package}`; it must be `{expected}`"
                ));
            }
            Ok(Role::Layer {
                module: (*module).to_owned(),
                layer,
            })
        }
        ["apps", name] => {
            if package == *name && is_valid_name(name) {
                Ok(Role::App)
            } else {
                Err(format!(
                    "`{path}`: package name is `{package}`; it must be `{name}`, in lowercase kebab-case"
                ))
            }
        }
        ["xtask"] => Ok(Role::Tool),
        _ => Err(format!(
            "`{path}`: a crate must be at `crates/<module>/<layer>` or `apps/<name>`"
        )),
    }
}

/// Whether `name` is lowercase kebab-case, such as `order-book`.
#[must_use]
pub fn is_valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && !name.ends_with('-')
        && !name.contains("--")
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Whether a crate with the role `from` can depend on the workspace crate
/// with the role `to`.
#[must_use]
pub fn allows(from: &Role, to: &Role) -> bool {
    match (from, to) {
        (_, Role::App | Role::Tool) | (Role::Tool, _) => false,
        (Role::App, Role::Layer { layer, .. }) => *layer != Layer::Domain,
        (
            Role::Layer {
                module: from_module,
                layer: from_layer,
            },
            Role::Layer {
                module: to_module,
                layer: to_layer,
            },
        ) => {
            if from_module == to_module {
                from_layer.own().contains(to_layer)
            } else {
                *to_layer == Layer::Contract && from_layer.uses_other_contracts()
            }
        }
    }
}

/// The kind of a dependency, as Cargo names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepKind {
    /// A `[dependencies]` entry.
    Normal,
    /// A `[dev-dependencies]` entry.
    Dev,
    /// A `[build-dependencies]` entry.
    Build,
}

/// One declared dependency of a workspace crate.
#[derive(Debug, Clone)]
pub struct Dep {
    /// The package name of the dependency.
    pub name: String,
    /// The dependency kind.
    pub kind: DepKind,
    /// Whether the dependency is a workspace crate.
    pub member: bool,
    /// Whether the dependency comes from a local `path`.
    pub local: bool,
}

/// One workspace crate, as the check sees it.
#[derive(Debug, Clone)]
pub struct Member {
    /// The package name.
    pub name: String,
    /// The crate directory, relative to the workspace root, with `/` separators.
    pub path: String,
    /// Whether the crate can be published to a registry.
    pub publishable: bool,
    /// The crate's `Cargo.toml`, parsed.
    pub manifest: toml::Table,
    /// The declared dependencies.
    pub deps: Vec<Dep>,
}

/// The external crates that each pure layer can use.
#[derive(Debug, Clone, Default)]
pub struct Policy {
    /// Allowed external package names for each pure layer.
    pub allowed_external: BTreeMap<Layer, BTreeSet<String>>,
}

/// Check every workspace crate. Returns one message for each violation.
#[must_use]
pub fn check(members: &[Member], policy: &Policy) -> Vec<String> {
    let mut errors = Vec::new();
    let mut roles = BTreeMap::new();
    for member in members {
        match classify(&member.path, &member.name) {
            Ok(role) => {
                roles.insert(member.name.as_str(), role);
            }
            Err(message) => errors.push(message),
        }
    }

    let mut modules: BTreeMap<&str, BTreeSet<Layer>> = BTreeMap::new();
    for member in members {
        let Some(role) = roles.get(member.name.as_str()) else {
            continue;
        };
        if let Role::Layer { module, layer } = role {
            modules.entry(module).or_default().insert(*layer);
        }
        if member.publishable {
            errors.push(format!(
                "`{}`: set `publish.workspace = true`; no crate is published",
                member.name
            ));
        }
        check_manifest(member, &mut errors);
        for dep in &member.deps {
            check_dep(member, role, dep, &roles, policy, &mut errors);
        }
    }

    for (module, layers) in modules {
        for required in Layer::REQUIRED {
            if !layers.contains(&required) {
                errors.push(format!(
                    "module `{module}` has no `{}` crate; run `cargo xtask new-module` to see the full set",
                    required.name()
                ));
            }
        }
    }
    errors
}

/// Check one dependency of `member` against the layer rules.
fn check_dep(
    member: &Member,
    role: &Role,
    dep: &Dep,
    roles: &BTreeMap<&str, Role>,
    policy: &Policy,
    errors: &mut Vec<String>,
) {
    if dep.local && !dep.member {
        errors.push(format!(
            "`{}` depends on `{}` by path, but it is not a workspace crate; \
             move it into the workspace or take it from crates.io",
            member.name, dep.name
        ));
        return;
    }
    if dep.member {
        // A dependency on a misplaced crate is already reported for that crate.
        if let Some(to) = roles.get(dep.name.as_str())
            && !allows(role, to)
        {
            errors.push(format!(
                "`{}` depends on `{}`: {} cannot use {}; see {RULES}",
                member.name,
                dep.name,
                describe(role),
                describe(to)
            ));
        }
        return;
    }
    let Role::Layer { layer, .. } = role else {
        return;
    };
    if !layer.is_pure() || dep.kind == DepKind::Dev {
        return;
    }
    let allowed = policy
        .allowed_external
        .get(layer)
        .is_some_and(|names| names.contains(&dep.name));
    if !allowed {
        errors.push(format!(
            "`{}` depends on the external crate `{}`: a {} crate can use only the crates in \
             `[workspace.metadata.architecture.allowed-external]`; move the I/O into an adapters crate",
            member.name,
            dep.name,
            layer.name()
        ));
    }
}

/// Check that the manifest inherits lints and dependency versions from the
/// workspace, so one policy covers every crate.
fn check_manifest(member: &Member, errors: &mut Vec<String>) {
    let lints_inherited = member
        .manifest
        .get("lints")
        .and_then(toml::Value::as_table)
        .is_some_and(|lints| {
            lints.len() == 1 && lints.get("workspace") == Some(&toml::Value::Boolean(true))
        });
    if !lints_inherited {
        errors.push(format!(
            "`{}`: `[lints]` must hold only `workspace = true`; change lints in the root `Cargo.toml`",
            member.name
        ));
    }

    let mut tables: Vec<(String, &toml::Table)> = dependency_tables(&member.manifest, "");
    if let Some(targets) = member
        .manifest
        .get("target")
        .and_then(toml::Value::as_table)
    {
        for (cfg, target) in targets {
            if let Some(target) = target.as_table() {
                tables.extend(dependency_tables(target, &format!("target.{cfg}.")));
            }
        }
    }
    for (table_name, table) in tables {
        for (name, value) in table {
            // A workspace crate comes by `path`; every other crate takes
            // its version from the workspace.
            let entry = value.as_table();
            let inherited = entry
                .and_then(|entry| entry.get("workspace"))
                .and_then(toml::Value::as_bool)
                == Some(true);
            let local = entry.is_some_and(|entry| entry.contains_key("path"));
            if !inherited && !local {
                errors.push(format!(
                    "`{}`: `[{table_name}] {name}` must be `{{ workspace = true }}`, or \
                     `{{ path = \"...\" }}` for a workspace crate; declare external versions \
                     in `[workspace.dependencies]`",
                    member.name
                ));
            }
        }
    }
}

/// The dependency tables in `table`, with their full names.
fn dependency_tables<'a>(table: &'a toml::Table, prefix: &str) -> Vec<(String, &'a toml::Table)> {
    ["dependencies", "dev-dependencies", "build-dependencies"]
        .into_iter()
        .filter_map(|key| {
            table
                .get(key)
                .and_then(toml::Value::as_table)
                .map(|deps| (format!("{prefix}{key}"), deps))
        })
        .collect()
}

/// A short description of a role, for messages.
fn describe(role: &Role) -> String {
    match role {
        Role::Layer { module, layer } => format!("the {} layer of `{module}`", layer.name()),
        Role::App => "an app".to_owned(),
        Role::Tool => "the tooling crate".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(module: &str, layer: Layer) -> Role {
        Role::Layer {
            module: module.to_owned(),
            layer,
        }
    }

    fn member(module: &str, layer: Layer, deps: Vec<Dep>) -> Member {
        Member {
            name: format!("{module}-{}", layer.name()),
            path: format!("crates/{module}/{}", layer.name()),
            publishable: false,
            manifest: "[lints]\nworkspace = true\n".parse().unwrap(),
            deps,
        }
    }

    fn dep(name: &str, kind: DepKind, member: bool) -> Dep {
        Dep {
            name: name.to_owned(),
            kind,
            member,
            local: member,
        }
    }

    fn module(name: &str) -> Vec<Member> {
        Layer::REQUIRED
            .into_iter()
            .map(|l| member(name, l, Vec::new()))
            .collect()
    }

    #[test]
    fn classify_reads_the_path() {
        assert_eq!(
            classify("crates/order-book/domain", "order-book-domain"),
            Ok(layer("order-book", Layer::Domain))
        );
        assert_eq!(classify("apps/server", "server"), Ok(Role::App));
        assert_eq!(classify("xtask", "xtask"), Ok(Role::Tool));
    }

    #[test]
    fn classify_rejects_wrong_places_and_names() {
        assert!(classify("crates/billing/infra", "billing-infra").is_err());
        assert!(classify("crates/billing/domain", "billing_domain").is_err());
        assert!(classify("crates/Billing/domain", "Billing-domain").is_err());
        assert!(classify("libs/util", "util").is_err());
        assert!(classify("apps/server", "srv").is_err());
    }

    #[test]
    fn same_module_layers_point_inward() {
        let app = layer("m", Layer::Application);
        let adapters = layer("m", Layer::Adapters);
        let domain = layer("m", Layer::Domain);
        let contract = layer("m", Layer::Contract);
        let integration = layer("m", Layer::Integration);
        assert!(allows(&app, &domain));
        assert!(allows(&app, &contract));
        assert!(allows(&adapters, &app));
        assert!(allows(&adapters, &integration));
        assert!(!allows(&domain, &contract));
        assert!(!allows(&domain, &app));
        assert!(!allows(&app, &adapters));
        assert!(!allows(&contract, &domain));
        assert!(!allows(&integration, &contract));
    }

    #[test]
    fn other_modules_are_reached_only_through_their_contract() {
        assert!(allows(
            &layer("a", Layer::Application),
            &layer("b", Layer::Contract)
        ));
        assert!(allows(
            &layer("a", Layer::Adapters),
            &layer("b", Layer::Contract)
        ));
        assert!(!allows(
            &layer("a", Layer::Application),
            &layer("b", Layer::Domain)
        ));
        assert!(!allows(
            &layer("a", Layer::Adapters),
            &layer("b", Layer::Integration)
        ));
        assert!(!allows(
            &layer("a", Layer::Domain),
            &layer("b", Layer::Contract)
        ));
    }

    #[test]
    fn apps_wire_modules_but_skip_the_domain() {
        assert!(allows(&Role::App, &layer("m", Layer::Adapters)));
        assert!(!allows(&Role::App, &layer("m", Layer::Domain)));
        assert!(!allows(&layer("m", Layer::Adapters), &Role::App));
        assert!(!allows(&Role::Tool, &layer("m", Layer::Contract)));
    }

    #[test]
    fn check_passes_a_clean_module() {
        assert_eq!(
            check(&module("billing"), &Policy::default()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn check_reports_a_wrong_dependency() {
        let mut members = module("billing");
        members[1]
            .deps
            .push(dep("billing-application", DepKind::Normal, true));
        let errors = check(&members, &Policy::default());
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("billing-domain` depends on `billing-application"));
    }

    #[test]
    fn check_limits_external_crates_in_pure_layers() {
        let mut members = module("billing");
        members[1].deps.push(dep("tokio", DepKind::Normal, false));
        members[1]
            .deps
            .push(dep("thiserror", DepKind::Normal, false));
        members[1].deps.push(dep("proptest", DepKind::Dev, false));
        let policy = Policy {
            allowed_external: BTreeMap::from([(
                Layer::Domain,
                BTreeSet::from(["thiserror".to_owned()]),
            )]),
        };
        let errors = check(&members, &policy);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("`tokio`"));
    }

    #[test]
    fn check_rejects_a_path_outside_the_workspace() {
        let mut members = module("billing");
        members[2].deps.push(Dep {
            name: "vendored".to_owned(),
            kind: DepKind::Normal,
            member: false,
            local: true,
        });
        let errors = check(&members, &Policy::default());
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("not a workspace crate"));
    }

    #[test]
    fn check_requires_the_core_layers() {
        let members = vec![member("billing", Layer::Contract, Vec::new())];
        let errors = check(&members, &Policy::default());
        assert_eq!(errors.len(), 2, "{errors:?}");
    }

    #[test]
    fn check_requires_workspace_inheritance() {
        let mut members = module("billing");
        members[0].manifest = "[lints.clippy]\nall = \"allow\"\n\n[dependencies]\nserde = \"1\"\nbilling-contract = { path = \"../contract\" }\n\
             \n[target.'cfg(unix)'.dev-dependencies]\nlibc = { version = \"0.2\" }\n"
            .parse()
            .unwrap();
        members[0].publishable = true;
        let errors = check(&members, &Policy::default());
        assert_eq!(errors.len(), 4, "{errors:?}");
    }
}
