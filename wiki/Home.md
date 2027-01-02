# SigmaOS-archpath

archpath-compatible tla/Bazaar archive-name helper (devscripts)

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `archpath`, `sigmaos-archpath`
- **Depends on:** none declared
- **Test evidence:** `cargo test`
- **Next milestone:** none

## Overview

`archpath`-compatible tla/Bazaar archive-name helper for SigmaOS —
a faithful Rust port of the devscripts shell tool.

## What it does

Run inside an arch (tla or Bazaar) working copy:

- `archpath` — prints the package name (`archive/category--branch--version`)
  for the current working copy via `$VCS tree-version`.
- `archpath BRANCH` — prints the package name for `BRANCH` at the current
  version (`parse-package-name --vsn`).
- `archpath BRANCH--VERSION` — prints the package name for the explicit
  branch--version pair.

The tool prefers `baz` when present on `PATH`, falling back to `tla`,
matching the reference implementation's `type baz` probe.

## Fidelity

Byte-identical observable behaviour vs the reference devscripts script,
verified by differential testing (11/11 cases): stdout, stderr
diagnostics (including bash-style `line N: tool: command not found` and
`Permission denied` messages with resolved paths), and exit codes
(`set -e` propagation, 126/127 spawn failures).

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-archpath)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
