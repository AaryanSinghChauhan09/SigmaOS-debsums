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

- Provides: debsums, sigmaos-debsums
- Depends on: sigmaos-md5sum (streaming MD5), system dpkg-query/dpkg-divert/dpkg-deb
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch.
- Cross-component wiring declared in `COMPONENT.toml`; exercised via `tools-sigmaos.sh`.

## AI agent rules for future development

See `AGENTS.md` — authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).
