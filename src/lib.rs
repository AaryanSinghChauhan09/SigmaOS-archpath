//! archpath-compatible tla/Bazaar archive-name helper — faithful port
//! of the devscripts shell script, including `set -e` exit propagation
//! and bash command-not-found diagnostics with source line numbers.

#![forbid(unsafe_code)]

use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// `type NAME` / command lookup: first PATH entry that exists and is
/// not a directory — bash's `type` does NOT require +x, and a later
/// exec failure reports the resolved path with "Permission denied".
fn which(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let cand = dir.join(name);
        if std::fs::metadata(&cand)
            .map(|m| !m.is_dir())
            .unwrap_or(false)
        {
            return Some(cand);
        }
    }
    None
}

/// Run `$PROGRAM <args>` capturing stdout like `$(...)`: trailing
/// newlines stripped. On spawn failure prints the bash-style
/// command-not-found diagnostic at the given script line and returns
/// 127; on nonzero exit returns the child's status (`set -e`).
fn cmd_subst(
    program: &str,
    resolved: Option<&PathBuf>,
    args: &[OsString],
    line: u32,
    prog: &str,
) -> Result<Vec<u8>, i32> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let out = match cmd.output() {
        Ok(o) => o,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let _ = writeln!(
                io::stderr(),
                "{}: line {}: {}: command not found",
                prog,
                line,
                program
            );
            return Err(127);
        }
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            let shown = resolved
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| program.to_string());
            let _ = writeln!(
                io::stderr(),
                "{}: line {}: {}: Permission denied",
                prog,
                line,
                shown
            );
            return Err(126);
        }
        Err(_) => return Err(126),
    };
    if !out.status.success() {
        return Err(out.status.code().unwrap_or(1));
    }
    let mut bytes = out.stdout;
    while bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    Ok(bytes)
}

fn os(s: &str) -> OsString {
    OsString::from(s)
}

/// Run archpath; `prog` is argv[0] verbatim (bash uses $0 in errors).
pub fn run(args: &[String], prog: &str) -> i32 {
    let program = if which("baz").is_some() { "baz" } else { "tla" };
    let resolved = which(program);
    let wanted = args.first().cloned().unwrap_or_default();

    // ME="$($PROGRAM tree-version)" — line 30.
    let me = match cmd_subst(program, resolved.as_ref(), &[os("tree-version")], 30, prog) {
        Ok(v) => v,
        Err(code) => return code,
    };

    let emit = |bytes: &[u8]| -> i32 {
        let mut out = io::stdout().lock();
        let _ = out.write_all(bytes);
        let _ = out.write_all(b"\n");
        0
    };

    if wanted.is_empty() {
        return emit(&me);
    }

    // ARCHIVE / CATEGORY — lines 33/34.
    let archive = match cmd_subst(
        program,
        resolved.as_ref(),
        &[
            os("parse-package-name"),
            os("--arch"),
            OsString::from_vec(me.clone()),
        ],
        33,
        prog,
    ) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let category = match cmd_subst(
        program,
        resolved.as_ref(),
        &[
            os("parse-package-name"),
            os("--category"),
            OsString::from_vec(me.clone()),
        ],
        34,
        prog,
    ) {
        Ok(v) => v,
        Err(code) => return code,
    };

    let mut line = Vec::new();
    line.extend_from_slice(&archive);
    line.push(b'/');
    line.extend_from_slice(&category);
    line.extend_from_slice(b"--");

    if wanted.contains("--") {
        // *--* case
        line.extend_from_slice(wanted.as_bytes());
        return emit(&line);
    }
    // VERSION — line 40.
    let version = match cmd_subst(
        program,
        resolved.as_ref(),
        &[
            os("parse-package-name"),
            os("--vsn"),
            OsString::from_vec(me),
        ],
        40,
        prog,
    ) {
        Ok(v) => v,
        Err(code) => return code,
    };
    line.extend_from_slice(wanted.as_bytes());
    line.extend_from_slice(b"--");
    line.extend_from_slice(&version);
    emit(&line)
}

#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;
