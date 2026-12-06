use std::{fs, path::Path, process::Command};

use tempfile::TempDir;

fn git(repository: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(repository)
        .args(arguments)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn commit(repository: &Path, message: &str) {
    git(repository, &["add", "."]);
    git(repository, &["commit", "-m", message]);
}

fn repository() -> TempDir {
    let directory = TempDir::new().unwrap();
    git(directory.path(), &["init", "-b", "main"]);
    git(
        directory.path(),
        &["config", "user.name", "Treemerge Tests"],
    );
    git(
        directory.path(),
        &["config", "user.email", "tests@example.invalid"],
    );
    directory
}

#[test]
fn install_and_uninstall_are_repository_local_and_idempotent() {
    let repository = repository();
    fs::write(repository.path().join(".gitattributes"), "*.bin binary\n").unwrap();

    for _ in 0..2 {
        let status = Command::new(env!("CARGO_BIN_EXE_treemerge"))
            .current_dir(repository.path())
            .arg("install")
            .status()
            .unwrap();
        assert!(status.success());
    }
    let driver = git(
        repository.path(),
        &["config", "--local", "merge.treemerge.driver"],
    );
    assert!(driver.contains("merge %O %A %B --path %P"));
    let attributes = fs::read_to_string(repository.path().join(".gitattributes")).unwrap();
    assert!(attributes.contains("*.bin binary"));
    assert_eq!(attributes.matches("# BEGIN TREEMERGE MANAGED").count(), 1);
    assert!(attributes.contains("*.py merge=treemerge"));

    let status = Command::new(env!("CARGO_BIN_EXE_treemerge"))
        .current_dir(repository.path())
        .arg("uninstall")
        .status()
        .unwrap();
    assert!(status.success());
    let attributes = fs::read_to_string(repository.path().join(".gitattributes")).unwrap();
    assert_eq!(attributes, "*.bin binary\n");
    let output = Command::new("git")
        .current_dir(repository.path())
        .args(["config", "--local", "merge.treemerge.driver"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn git_merges_independent_python_additions_without_conflicts() {
    let repository = repository();
    let source = repository.path().join("example.py");
    fs::write(&source, "def original():\n    return 0\n").unwrap();
    commit(repository.path(), "base");
    git(repository.path(), &["checkout", "-b", "theirs"]);
    fs::write(
        &source,
        "def original():\n    return 0\n\ndef theirs():\n    return 2\n",
    )
    .unwrap();
    commit(repository.path(), "add theirs");
    git(repository.path(), &["checkout", "main"]);
    fs::write(
        &source,
        "def original():\n    return 0\n\ndef ours():\n    return 1\n",
    )
    .unwrap();
    commit(repository.path(), "add ours");

    let status = Command::new(env!("CARGO_BIN_EXE_treemerge"))
        .current_dir(repository.path())
        .arg("install")
        .status()
        .unwrap();
    assert!(status.success());
    commit(repository.path(), "install merge driver");

    git(repository.path(), &["merge", "theirs"]);
    let merged = fs::read_to_string(source).unwrap();
    assert!(merged.contains("def ours():"));
    assert!(merged.contains("def theirs():"));
    assert!(!merged.contains("<<<<<<<"));
}
