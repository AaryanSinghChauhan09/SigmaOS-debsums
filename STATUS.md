# SigmaOS-debsums — Current Working & Connection Status

## Component

- **Name:** SigmaOS-debsums
- **Description:** debsums-compatible check of installed package files against dpkg md5sums metadata
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
- Differential verification: 32/32 cases byte-identical to the reference debsums tool.

## Contract

- Provides:  `debsums`, `sigmaos-debsums`
- Depends on: sigmaos-md5sum (streaming MD5), system dpkg-query/dpkg-divert/dpkg-deb
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch.
- Cross-component wiring declared in `COMPONENT.toml`; exercised via `tools-sigmaos.sh`.

## Debian-track readiness (agent guide)

This component ships as a `sigmaos-*` `.deb` in the `trixie-sigmaos` apt
overlay: `scripts/build-deb.sh` builds it, `tests/build-deb.sh` verifies
control fields/payload, and the `deb-lintian` CI job gates on lintian
errors. Open release gates before it is "ready to use" on installed
systems:

1. **Signed publish** — the `.deb` must be ingested into the
   `trixie-sigmaos` reprepro suite by `SigmaOS-pkgs-deb`
   (`publish-deb.sh`) with a maintainer-held GPG signing key
   (`SIGMAOS_DEB_SIGN_KEY` from CI secrets, never committed).
2. **Repo hosting** — the suite must be served over HTTPS and referenced
   via `SIGMAOS_DEB_REPO_URL` when building the Debian live image.
3. **Installed-system verification** — `apt install sigmaos-*` on a
   clean trixie system; `piuparts` install/upgrade and `autopkgtest`
   smoke (`--help`, exit codes) are still TODO in CI.
4. **Parity upkeep** — keep differential tests vs the reference tool
   current as Debian point releases land; bump `COMPONENT.toml`
   `next_milestone` when a gate flips.

### Maintenance & R&D (Debian-like stability)

- Track Debian `debsums` stable releases and backport safe integrity-check
  semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every `debsums` option vs. Debian reference
  behavior, with exit-code fidelity notes.
- Regression watch: run `debsums` differential tests (32/32 byte-identical
  cases) on every Debian point release in CI; record results in
  `wiki/Regression-matrix.md`.
- Research: streaming checksum verification with BLAKE3/SHA-256 for faster
  installed-file audits on large rootfs trees.

## AI agent rules for future development

See `AGENTS.md` — authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** --generate md5sums authoring for .deb archives
- **Test evidence:** cargo test; tests/build-deb.sh: dpkg-deb pack + --help
- Declared next milestone: --generate md5sums authoring for .deb archives
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
