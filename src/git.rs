use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, bail};

use crate::languages::SUPPORTED_EXTENSIONS;

const DRIVER_NAME: &str = "treemerge";
const BEGIN_MARKER: &str = "# BEGIN TREEMERGE MANAGED";
const END_MARKER: &str = "# END TREEMERGE MANAGED";

/// Install the repository-local merge driver and managed attributes block.
///
/// # Errors
///
/// Returns an error if the directory is not a repository root, Git
/// configuration fails, or `.gitattributes` cannot be written.
pub fn install(repository: &Path) -> Result<()> {
    ensure_repository(repository)?;
    let executable = std::env::current_exe().context("locate the treemerge executable")?;
    let command = format!(
        "\"{}\" merge %O %A %B --path %P",
        git_quote_path(&executable)
    );
    git(
        repository,
        &[
            "config",
            "--local",
            "merge.treemerge.name",
            "AST-aware semantic merge",
        ],
    )?;
    git(
        repository,
        &["config", "--local", "merge.treemerge.driver", &command],
    )?;
    git(
        repository,
        &["config", "--local", "merge.treemerge.recursive", "text"],
    )?;

    let attributes = repository.join(".gitattributes");
    let existing = fs::read_to_string(&attributes).unwrap_or_default();
    let updated = add_managed_block(&existing, &managed_block());
    fs::write(&attributes, updated).context("write .gitattributes")?;
    println!("Installed treemerge for this repository.");
    println!("Commit .gitattributes so collaborators use the same file mappings.");
    Ok(())
}

/// Remove only configuration and attributes owned by treemerge.
///
/// # Errors
///
/// Returns an error if the directory is not a repository root, Git
/// configuration fails, or `.gitattributes` cannot be updated.
pub fn uninstall(repository: &Path) -> Result<()> {
    ensure_repository(repository)?;
    // An absent key is already uninstalled; other Git errors remain fatal.
    for key in [
        "merge.treemerge.name",
        "merge.treemerge.driver",
        "merge.treemerge.recursive",
    ] {
        let output = Command::new("git")
            .current_dir(repository)
            .args(["config", "--local", "--unset-all", key])
            .output()
            .context("run git config")?;
        if !output.status.success() && output.status.code() != Some(5) {
            bail!(
                "could not remove {key}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
    }

    let attributes = repository.join(".gitattributes");
    if let Ok(existing) = fs::read_to_string(&attributes) {
        fs::write(&attributes, remove_managed_block(&existing)).context("update .gitattributes")?;
    }
    println!("Uninstalled treemerge from this repository.");
    Ok(())
}

fn ensure_repository(repository: &Path) -> Result<()> {
    let output = Command::new("git")
        .current_dir(repository)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .context("run git; install Git and try again")?;
    if !output.status.success() {
        bail!("{} is not inside a Git work tree", repository.display());
    }
    let root = String::from_utf8(output.stdout).context("Git returned a non-UTF-8 path")?;
    let root = PathBuf::from(root.trim());
    if canonical_or_original(&root) != canonical_or_original(repository) {
        bail!("run treemerge from the repository root: {}", root.display());
    }
    Ok(())
}

fn canonical_or_original(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn git(repository: &Path, arguments: &[&str]) -> Result<()> {
    let status = Command::new("git")
        .current_dir(repository)
        .args(arguments)
        .status()
        .context("run git config")?;
    if !status.success() {
        bail!("git {} failed", arguments.join(" "));
    }
    Ok(())
}

fn git_quote_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace('"', "\\\"")
}

fn managed_block() -> String {
    let mut block = format!("{BEGIN_MARKER}\n");
    for extension in SUPPORTED_EXTENSIONS {
        writeln!(block, "*.{extension} merge={DRIVER_NAME}")
            .expect("writing to a String cannot fail");
    }
    block.push_str(END_MARKER);
    block.push('\n');
    block
}

fn add_managed_block(existing: &str, block: &str) -> String {
    let without_old = remove_managed_block(existing);
    let mut output = without_old.trim_end().to_owned();
    if !output.is_empty() {
        output.push_str("\n\n");
    }
    output.push_str(block);
    output
}

fn remove_managed_block(existing: &str) -> String {
    let mut lines = Vec::new();
    let mut managed = false;
    for line in existing.lines() {
        if line.trim() == BEGIN_MARKER {
            managed = true;
            while lines.last().is_some_and(|line: &String| line.is_empty()) {
                lines.pop();
            }
            continue;
        }
        if managed && line.trim() == END_MARKER {
            managed = false;
            continue;
        }
        if !managed {
            lines.push(line.to_owned());
        }
    }
    let mut output = lines.join("\n");
    if !output.is_empty() {
        output.push('\n');
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_update_is_idempotent_and_preserves_custom_rules() {
        let original = "*.bin binary\n";
        let once = add_managed_block(original, &managed_block());
        let twice = add_managed_block(&once, &managed_block());
        assert_eq!(once, twice);
        assert!(twice.starts_with("*.bin binary\n"));
        assert_eq!(twice.matches(BEGIN_MARKER).count(), 1);
        assert_eq!(remove_managed_block(&twice), original);
    }
}
