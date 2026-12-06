use std::{fs, path::Path, process::Command};

use tempfile::TempDir;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_treemerge")
}

fn write(directory: &Path, name: &str, contents: &str) -> std::path::PathBuf {
    let path = directory.join(name);
    fs::write(&path, contents).unwrap();
    path
}

#[test]
fn merge_writes_ours_and_returns_zero_for_independent_additions() {
    let directory = TempDir::new().unwrap();
    let base = write(
        directory.path(),
        "base.py",
        "def original():\n    return 0\n",
    );
    let ours = write(
        directory.path(),
        "ours.py",
        "def original():\n    return 0\n\ndef ours():\n    return 1\n",
    );
    let theirs = write(
        directory.path(),
        "theirs.py",
        "def original():\n    return 0\n\ndef theirs():\n    return 2\n",
    );

    let output = Command::new(binary())
        .arg("merge")
        .args([&base, &ours, &theirs])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let merged = fs::read_to_string(ours).unwrap();
    assert!(merged.contains("def ours():"));
    assert!(merged.contains("def theirs():"));
    assert!(!merged.contains("<<<<<<<"));
}

#[test]
fn merge_returns_one_and_marks_only_the_conflicting_function() {
    let directory = TempDir::new().unwrap();
    let base = write(
        directory.path(),
        "base.ts",
        "function calculate(): number { return 1; }\n\nfunction stable(): number { return 2; }\n",
    );
    let ours = write(
        directory.path(),
        "ours.ts",
        "function calculate(): number { return 10; }\n\nfunction stable(): number { return 2; }\n",
    );
    let theirs = write(
        directory.path(),
        "theirs.ts",
        "function calculate(): number { return 100; }\n\nfunction stable(): number { return 2; }\n",
    );

    let status = Command::new(binary())
        .arg("merge")
        .args([&base, &ours, &theirs])
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1));
    let merged = fs::read_to_string(ours).unwrap();
    assert!(merged.contains("<<<<<<< ours"));
    assert!(merged.contains("======="));
    assert!(merged.contains(">>>>>>> theirs"));
    assert!(merged.contains("function stable(): number { return 2; }"));
}

#[test]
fn unsupported_files_return_an_operational_error() {
    let directory = TempDir::new().unwrap();
    let base = write(directory.path(), "base.txt", "base\n");
    let ours = write(directory.path(), "ours.txt", "ours\n");
    let theirs = write(directory.path(), "theirs.txt", "theirs\n");
    let output = Command::new(binary())
        .arg("merge")
        .args([&base, &ours, &theirs])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(fs::read_to_string(ours).unwrap(), "ours\n");
}
