mod manifest;
mod version;
mod workspace;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process::Command;

use version::{bump_version, parse_version, BumpLevel};
use workspace::Workspace;

#[derive(Parser)]
#[command(version, about = "Bump package versions in Cargo workspaces")]
struct Cli {
    #[command(subcommand)]
    command: BumpCommand,
}

#[derive(Subcommand)]
enum BumpCommand {
    /// Get the current version
    Get,
    /// Bump the patch version (0.0.X)
    Patch,
    /// Bump the minor version (0.X.0)
    Minor,
    /// Bump the major version (X.0.0)
    Major,
}

fn main() -> Result<()> {
    // Skip "bump" arg when invoked as `cargo bump`
    let mut args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("bump") {
        args.remove(1);
    }
    let cli = Cli::parse_from(args);

    match cli.command {
        BumpCommand::Get => cmd_get()?,
        BumpCommand::Patch => cmd_bump(BumpLevel::Patch)?,
        BumpCommand::Minor => cmd_bump(BumpLevel::Minor)?,
        BumpCommand::Major => cmd_bump(BumpLevel::Major)?,
    }

    Ok(())
}

fn cmd_get() -> Result<()> {
    let workspace = Workspace::discover()?;
    let version = workspace.get_version()?;
    println!("{}", version);
    Ok(())
}

fn cmd_bump(level: BumpLevel) -> Result<()> {
    let mut workspace = Workspace::discover()?;

    // Get current version
    let current = parse_version(workspace.get_version()?)?;
    let new_version = bump_version(&current, level);
    let new_version_str = new_version.to_string();

    // Update root manifest version
    workspace.set_version(&new_version_str);

    // Update path dependencies that reference root
    workspace.update_path_dependencies(&new_version_str)?;

    // Save all modified manifests
    workspace.save_all()?;

    // Update Cargo.lock
    Command::new("cargo")
        .args(["update", "--workspace"])
        .status()?;

    println!("{} -> {}", current, new_version);

    Ok(())
}
