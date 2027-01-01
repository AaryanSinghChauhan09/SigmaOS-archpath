# AGENTS.md — SigmaOS-archpath

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; tests follow AAA pattern.
- No unsafe code (`#![forbid(unsafe_code)]` spirit — none used).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Fidelity contract: byte-identical output/exit codes vs the reference
  devscripts implementation, including stderr diagnostics and quirks.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Component notes

- `archpath`-compatible tla/Bazaar archive-name helper: prefers `baz`
  over `tla` on PATH, delegates `tree-version`/`parse-package-name`
  calls, reproduces bash `set -e` exit codes and line-numbered
  command-not-found / Permission-denied diagnostics.

## Repository Skill

- Read `.agents/skills/sigmaos-archpath-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
