use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use treemerge::{git, handler_for_path, merge};

#[derive(Debug, Parser)]
#[command(
    name = "treemerge",
    version,
    about = "AST-aware semantic Git merge driver"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Perform a three-way merge and write the result to OURS.
    Merge {
        /// Common ancestor (%O).
        base_path: PathBuf,
        /// Current branch and output file (%A).
        ours_path: PathBuf,
        /// Other branch (%B).
        theirs_path: PathBuf,
        /// Original repository path (%P), used to select the language.
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Configure the merge driver in the current Git repository.
    Install,
    /// Remove treemerge configuration from the current Git repository.
    Uninstall,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(has_conflicts) => ExitCode::from(u8::from(has_conflicts)),
        Err(error) => {
            eprintln!("treemerge: {error:#}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<bool> {
    match cli.command {
        Command::Merge {
            base_path,
            ours_path,
            theirs_path,
            path,
        } => merge_files(&base_path, &ours_path, &theirs_path, path.as_deref()),
        Command::Install => {
            git::install(&std::env::current_dir().context("locate current directory")?)?;
            Ok(false)
        }
        Command::Uninstall => {
            git::uninstall(&std::env::current_dir().context("locate current directory")?)?;
            Ok(false)
        }
    }
}

fn merge_files(
    base_path: &Path,
    ours_path: &Path,
    theirs_path: &Path,
    original_path: Option<&Path>,
) -> Result<bool> {
    let language_path = original_path.unwrap_or(ours_path);
    let handler = handler_for_path(language_path).with_context(|| {
        format!(
            "unsupported file extension: {}; use Git's default text driver",
            language_path.display()
        )
    })?;
    let base = read_source(base_path)?;
    let ours = read_source(ours_path)?;
    let theirs = read_source(theirs_path)?;
    let outcome = merge(handler, &base, &ours, &theirs);
    fs::write(ours_path, outcome.text)
        .with_context(|| format!("write merged file {}", ours_path.display()))?;
    if outcome.has_conflicts {
        eprintln!("treemerge: semantic conflicts require manual resolution");
    }
    Ok(outcome.has_conflicts)
}

fn read_source(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    if bytes.contains(&0) {
        bail!("{} is a binary file", path.display());
    }
    String::from_utf8(bytes).with_context(|| format!("{} is not valid UTF-8", path.display()))
}
