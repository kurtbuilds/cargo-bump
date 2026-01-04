use anyhow::{anyhow, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use toml_edit::{value, DocumentMut, Item};

pub struct Manifest {
    pub path: PathBuf,
    pub document: DocumentMut,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Dependency {
    pub name: String,
    pub path: Option<String>,
    pub version: Option<String>,
}

impl Manifest {
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let document: DocumentMut = content
            .parse()
            .with_context(|| format!("Failed to parse {}", path.display()))?;
        Ok(Self {
            path: path.to_path_buf(),
            document,
        })
    }

    pub fn save(&self) -> Result<()> {
        fs::write(&self.path, self.document.to_string())
            .with_context(|| format!("Failed to write {}", self.path.display()))
    }

    pub fn package_version(&self) -> Option<&str> {
        self.document
            .get("package")?
            .get("version")?
            .as_str()
    }

    pub fn set_package_version(&mut self, version: &str) {
        self.document["package"]["version"] = value(version);
    }

    pub fn workspace_package_version(&self) -> Option<&str> {
        self.document
            .get("workspace")?
            .get("package")?
            .get("version")?
            .as_str()
    }

    pub fn set_workspace_package_version(&mut self, version: &str) {
        self.document["workspace"]["package"]["version"] = value(version);
    }

    pub fn is_workspace_root(&self) -> bool {
        self.document.get("workspace").is_some()
    }

    pub fn workspace_members(&self) -> Vec<String> {
        self.document
            .get("workspace")
            .and_then(|w| w.get("members"))
            .and_then(|m| m.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn workspace_dependencies(&self) -> Vec<Dependency> {
        self.parse_dependencies_table(
            self.document
                .get("workspace")
                .and_then(|w| w.get("dependencies")),
        )
    }

    pub fn dependencies(&self) -> Vec<Dependency> {
        self.parse_dependencies_table(self.document.get("dependencies"))
    }

    fn parse_dependencies_table(&self, table: Option<&Item>) -> Vec<Dependency> {
        let Some(table) = table.and_then(|t| t.as_table_like()) else {
            return Vec::new();
        };

        table
            .iter()
            .map(|(name, item)| {
                let (version, path) = if let Some(s) = item.as_str() {
                    (Some(s.to_string()), None)
                } else if let Some(t) = item.as_table_like() {
                    (
                        t.get("version").and_then(|v| v.as_str()).map(String::from),
                        t.get("path").and_then(|v| v.as_str()).map(String::from),
                    )
                } else {
                    (None, None)
                };

                Dependency {
                    name: name.to_string(),
                    version,
                    path,
                }
            })
            .collect()
    }

    pub fn set_workspace_dependency_version(&mut self, name: &str, version: &str) -> Result<()> {
        let dep = self.document["workspace"]["dependencies"]
            .get_mut(name)
            .ok_or_else(|| anyhow!("Dependency {} not found in workspace.dependencies", name))?;

        if let Some(table) = dep.as_table_like_mut() {
            table.insert("version", value(version));
        }
        Ok(())
    }

    pub fn set_dependency_version(&mut self, name: &str, version: &str) -> Result<()> {
        let dep = self.document["dependencies"]
            .get_mut(name)
            .ok_or_else(|| anyhow!("Dependency {} not found in dependencies", name))?;

        if let Some(table) = dep.as_table_like_mut() {
            table.insert("version", value(version));
        }
        Ok(())
    }
}
