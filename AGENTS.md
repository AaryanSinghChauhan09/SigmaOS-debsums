# AGENTS.md — SigmaOS-debsums

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.
- Fidelity target: byte-identical observable behaviour vs the reference
  tool where applicable.

## Component notes

- `debsums`-compatible package integrity checker: verifies installed files
  against `/var/lib/dpkg/info/*.md5sums` using `dpkg-query`,
  `dpkg-divert`, `dpkg --compare-versions`, and `dpkg-deb` metadata —
  mirroring the reference tool's delegation model.
- Options: `-a/--all`, `-e/--config`, `-c/--changed`, `-l/--list-missing`,
  `-s/--silent`, `-x/--report-mismatches`, `-m/--md5sums=FILE`,
  `-r/--root=DIR`, `-d/--admindir=DIR`, `-p/--deb-path`,
  `-g/--generate`, `--no-locale-purge`, `--no-prelink`,
  `--ignore-obsolete`, `--ignore-permissions`, `--help`, `--version`.

## Repository Skill

- Read `.agents/skills/sigmaos-debsums-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.

## Debian / Mint Track (Stability & Packaging)

- [ ] Signed .deb publish into trixie-sigmaos via SigmaOS-pkgs-deb/scripts/publish-deb.sh
- [ ] Installed-system verification on clean trixie: apt install sigmaos-debsums
- [ ] Output byte-identical to Debian reference implementation on trixie

Maintenance & R&D (Debian-like stability):

- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI; record results in wiki/Regression-matrix.md.
