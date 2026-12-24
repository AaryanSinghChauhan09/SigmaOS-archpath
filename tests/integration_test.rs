//! AAA integration tests for archpath — stub baz/tla on PATH.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "archpath-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&d).unwrap();
    d
}

fn stub(dir: &Path, name: &str, body: &str) {
    let p = dir.join(name);
    fs::write(&p, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn baz_stub(dir: &Path) {
    stub(
        dir,
        "baz",
        "#!/bin/sh\ncase \"$1\" in\n tree-version) echo \"pkg--main--1.2-3\";;\n parse-package-name) case \"$2\" in --arch) echo archiveX;; --category) echo catY;; --vsn) echo 9.9;; esac;;\nesac\n",
    );
}

fn run(bin_dir: &Path, args: &[&str]) -> (String, String, i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_archpath"))
        .args(args)
        .env("PATH", bin_dir)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn test_no_args_prints_tree_version() {
    // Arrange
    let dir = tmpdir("noargs");
    baz_stub(&dir);

    // Act
    let (out, err, rc) = run(&dir, &[]);

    // Assert
    assert_eq!(rc, 0);
    assert_eq!(out, "pkg--main--1.2-3\n");
    assert!(err.is_empty());
}

#[test]
fn test_branch_arg_uses_current_version() {
    // Arrange
    let dir = tmpdir("branch");
    baz_stub(&dir);

    // Act
    let (out, _, rc) = run(&dir, &["new-feature"]);

    // Assert
    assert_eq!(rc, 0);
    assert_eq!(out, "archiveX/catY--new-feature--9.9\n");
}

#[test]
fn test_branch_version_arg_passes_through() {
    // Arrange
    let dir = tmpdir("bv");
    baz_stub(&dir);

    // Act
    let (out, _, rc) = run(&dir, &["releases--1.0"]);

    // Assert
    assert_eq!(rc, 0);
    assert_eq!(out, "archiveX/catY--releases--1.0\n");
}

#[test]
fn test_tla_fallback_when_no_baz() {
    // Arrange
    let dir = tmpdir("tla");
    stub(
        &dir,
        "tla",
        "#!/bin/sh\ncase \"$1\" in tree-version) echo tla--br--2.0;; parse-package-name) echo TLA-$2;; esac\n",
    );

    // Act
    let (out, _, rc) = run(&dir, &["feat"]);

    // Assert
    assert_eq!(rc, 0);
    assert_eq!(
        out,
        "TLA---arch/TLA---category--feat--TLA---vsn\n"
    );
}

#[test]
fn test_missing_tool_reports_line_30() {
    // Arrange: empty PATH dir — neither baz nor tla exists
    let dir = tmpdir("missing");

    // Act
    let (_, err, rc) = run(&dir, &[]);

    // Assert
    assert_eq!(rc, 127);
    assert!(err.contains(": line 30: tla: command not found"));
}

#[test]
fn test_nonzero_tool_exit_propagates() {
    // Arrange: baz exists but fails
    let dir = tmpdir("fail");
    stub(&dir, "baz", "#!/bin/sh\nexit 3\n");

    // Act
    let (_, _, rc) = run(&dir, &[]);

    // Assert
    assert_eq!(rc, 3);
}
