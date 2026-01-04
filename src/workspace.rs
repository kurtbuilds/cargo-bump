use crate::manifest::Manifest;
use anyhow::{anyhow, Context, Result};
use glob::glob;
use std::path::{Path, PathBuf};

pub struct Workspace {
    pub root: PathBuf,
    pub root_manifest: Manifest,
    pub members: Vec<Member>,
}

pub struct Member {
    pub path: PathBuf,
    pub manifest: Manifest,
}

impl Workspace {
    pub fn discover() -> Result<Self> {
        let cwd = std::env::current_dir().context("Failed to get current directory")?;
        let root = Self::find_root(&cwd)?;
        let manifest_path = root.join("Cargo.toml");
        let root_manifest = Manifest::load(&manifest_path)?;

        let members = if root_manifest.is_workspace_root() {
            Self::resolve_members(&root, &root_manifest.workspace_members())?
        } else {
            Vec::new()
        };

        Ok(Self {
            root,
            root_manifest,
            members,
        })
    }

    fn find_root(start: &Path) -> Result<PathBuf> {
        let mut current = start.to_path_buf();
        loop {
            let cargo_toml = current.join("Cargo.toml");
            if cargo_toml.exists() {
                let manifest = Manifest::load(&cargo_toml)?;
                if manifest.is_workspace_root() {
                    return Ok(current);
                }
                // Check if this is a single package (no workspace parent)
                if manifest.package_version().is_some() {
                    // Look for workspace parent
                    if let Some(parent) = current.parent() {
                        let parent_cargo = parent.join("Cargo.toml");
                        if parent_cargo.exists() {
                            let parent_manifest = Manifest::load(&parent_cargo)?;
                            if parent_manifest.is_workspace_root() {
                                return Ok(parent.to_path_buf());
                            }
                        }
                    }
                    // No workspace parent, this is the root
                    return Ok(current);
                }
            }
            if !current.pop() {
                break;
            }
        }
        Err(anyhow!("Could not find Cargo.toml"))
    }

    fn resolve_members(root: &Path, patterns: &[String]) -> Result<Vec<Member>> {
        let mut members = Vec::new();

        for pattern in patterns {
            let full_pattern = root.join(pattern).join("Cargo.toml");
            let pattern_str = full_pattern
                .to_str()
                .ok_or_else(|| anyhow!("Invalid path pattern"))?;

            for entry in glob(pattern_str).context("Failed to read glob pattern")? {
                let cargo_toml = entry.context("Failed to read glob entry")?;
                let member_path = cargo_toml.parent().unwrap().to_path_buf();
                let manifest = Manifest::load(&cargo_toml)?;
                members.push(Member {
                    path: member_path,
                    manifest,
                });
            }
        }

        Ok(members)
    }

    pub fn get_version(&self) -> Result<&str> {
        if let Some(v) = self.root_manifest.workspace_package_version() {
            return Ok(v);
        }
        if let Some(v) = self.root_manifest.package_version() {
            return Ok(v);
        }
        Err(anyhow!(
            "No version found (expected [workspace.package].version or [package].version)"
        ))
    }

    pub fn has_workspace_version(&self) -> bool {
        self.root_manifest.workspace_package_version().is_some()
    }

    pub fn set_version(&mut self, version: &str) {
        if self.has_workspace_version() {
            self.root_manifest.set_workspace_package_version(version);
        } else {
            self.root_manifest.set_package_version(version);
        }
    }

    pub fn update_path_dependencies(&mut self, new_version: &str) -> Result<()> {
        let root_canonical = self.root.canonicalize()?;

        // Update workspace dependencies
        for dep in self.root_manifest.workspace_dependencies() {
            if let Some(path) = &dep.path {
                let dep_path = self.root.join(path).canonicalize().ok();
                if dep_path.as_ref() == Some(&root_canonical) {
                    self.root_manifest
                        .set_workspace_dependency_version(&dep.name, new_version)?;
                }
            }
        }

        // Update member dependencies that point to root
        for member in &mut self.members {
            let member_dir = &member.path;
            for dep in member.manifest.dependencies() {
                if let Some(path) = &dep.path {
                    let dep_path = member_dir.join(path).canonicalize().ok();
                    if dep_path.as_ref() == Some(&root_canonical) {
                        member.manifest.set_dependency_version(&dep.name, new_version)?;
                    }
                }
            }
        }

        Ok(())
    }

    pub fn save_all(&self) -> Result<()> {
        self.root_manifest.save()?;
        for member in &self.members {
            member.manifest.save()?;
        }
        Ok(())
    }
}
