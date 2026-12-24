# STATUS — SigmaOS-archpath

## Current state

- **Working:** yes — faithful port of devscripts `archpath` (46-line bash).
- **Verified:** 11/11 differential cases byte-identical vs reference
  (stdout+stderr+exit code), covering baz/tla selection, branch and
  branch--version args, extra-arg ignoring, missing-tool (127),
  non-executable tool (126 + resolved-path diagnostic), tool failure
  exit propagation, and directory-named-baz rejection.
- **Tests:** 6 AAA integration tests green (`cargo test`).
- **Gates:** `cargo build`, `cargo test`, `cargo clippy -D warnings`,
  `cargo fmt --check` all clean.

## Contract

- `provides`: `archpath`, `sigmaos-archpath`
- `depends_on`: none (delegates to `baz`/`tla` at runtime like the
  reference)

## Known limitations

- Patch-tool argument vectors are `String`-typed (argv must be UTF-8);
  the reference tolerates arbitrary bytes. Non-UTF-8 argv panics in
  `std::env::args` — same limitation as most fleet CLI ports.
- `type` semantics modelled as PATH file-exists (non-directory); shell
  functions/aliases named `baz` are not visible to the binary.

## Next steps

- None planned; component is complete for its scope.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none
- **Test evidence:** cargo test
- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
