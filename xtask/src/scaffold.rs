//! The module scaffold: the five layer crates of a new module.

use crate::arch::{self, Layer};

/// One file to write, with its path relative to the workspace root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// The path, with `/` separators.
    pub path: String,
    /// The file content.
    pub content: String,
}

/// The files of a new module with the name `module`.
///
/// # Errors
///
/// Returns a message if `module` is not lowercase kebab-case.
pub fn module_files(module: &str) -> Result<Vec<File>, String> {
    if !arch::is_valid_name(module) {
        return Err(format!(
            "module name `{module}` must be lowercase kebab-case, such as `order-book`"
        ));
    }
    let mut files = Vec::new();
    for layer in Layer::ALL {
        let dir = format!("crates/{module}/{}", layer.name());
        files.push(File {
            path: format!("{dir}/Cargo.toml"),
            content: manifest(module, layer),
        });
        files.push(File {
            path: format!("{dir}/src/lib.rs"),
            content: format!("//! {}\n", purpose(module, layer)),
        });
    }
    Ok(files)
}

/// The `Cargo.toml` of one layer crate.
fn manifest(module: &str, layer: Layer) -> String {
    // The integration crate keeps its own version: it follows semver for
    // outside systems, and `check:rust:semver` checks it.
    let version = if layer == Layer::Integration {
        "version = \"0.1.0\""
    } else {
        "version.workspace = true"
    };
    // The key order is the order that `tombi format` writes.
    format!(
        "[package]\n\
         name = \"{module}-{name}\"\n\
         {version}\n\
         edition.workspace = true\n\
         rust-version.workspace = true\n\
         description = \"{description}\"\n\
         publish.workspace = true\n\
         \n\
         [lints]\n\
         workspace = true\n",
        name = layer.name(),
        description = summary(module, layer),
    )
}

/// A one-line summary of a layer crate, for `description`.
fn summary(module: &str, layer: Layer) -> String {
    match layer {
        Layer::Contract => format!("The public contract of the {module} module"),
        Layer::Domain => format!("The business rules of the {module} module"),
        Layer::Application => format!("The use cases of the {module} module"),
        Layer::Adapters => format!("The adapters of the {module} module"),
        Layer::Integration => format!("The external contract of the {module} module"),
    }
}

/// The crate documentation of a layer crate: what belongs in it.
fn purpose(module: &str, layer: Layer) -> String {
    let rule = match layer {
        Layer::Contract => {
            "The traits, types and errors that other modules use. \
             Other modules depend only on this crate."
        }
        Layer::Domain => {
            "Entities, value objects and domain errors. \
             No I/O and no other workspace crate."
        }
        Layer::Application => {
            "Use cases that implement the contract. \
             This crate declares a port trait for each outside resource that it needs."
        }
        Layer::Adapters => {
            "Implementations of the ports and inbound entry points. \
             All I/O of the module lives here."
        }
        Layer::Integration => {
            "Versioned wire types for outside systems. \
             A breaking change needs a new major version."
        }
    };
    format!("{}.\n//!\n//! {rule}", summary(module, layer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arch::{Member, Policy, check};

    #[test]
    fn module_files_rejects_a_bad_name() {
        assert!(module_files("Billing").is_err());
        assert!(module_files("order_book").is_err());
    }

    #[test]
    fn scaffold_passes_the_architecture_check() {
        let files = module_files("order-book").unwrap();
        assert_eq!(files.len(), 10);
        let members: Vec<Member> = files
            .iter()
            .filter_map(|file| {
                let dir = file.path.strip_suffix("/Cargo.toml")?;
                let manifest: toml::Table = file.content.parse().unwrap();
                let name = manifest["package"]["name"].as_str().unwrap().to_owned();
                Some(Member {
                    name,
                    path: dir.to_owned(),
                    publishable: false,
                    manifest,
                    deps: Vec::new(),
                })
            })
            .collect();
        assert_eq!(members.len(), 5);
        assert_eq!(check(&members, &Policy::default()), Vec::<String>::new());
    }
}
