# SigmaOS-debsums Component Wiki

debsums-compatible check of installed package files against dpkg md5sums metadata

## Overview

SigmaOS-debsums is a SigmaOS component. **Language:** rust · **Tier:** 3 · **Stability:** beta

**Provides:** `debsums`, `sigmaos-debsums`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** cargo test; tests/build-deb.sh: dpkg-deb pack + --help

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** --generate md5sums authoring for .deb archives

## Maintenance & R&D (Debian-like stability)

- Track Debian `debsums` stable releases and backport safe integrity-check semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every `debsums` option vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run `debsums` differential tests (32/32 byte-identical cases) on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: streaming checksum verification with BLAKE3/SHA-256 for faster installed-file audits on large rootfs trees.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
