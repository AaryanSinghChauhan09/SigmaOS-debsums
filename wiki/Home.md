# SigmaOS-debsums Wiki

Welcome to the SigmaOS-debsums documentation.

debsums-compatible check of installed package files against dpkg md5sums metadata.

## Pages

- [debsums_Wiki](debsums_Wiki.md)

## Quick links

- [README](../README.md) — quick-start and usage
- [COMPONENT.toml](../COMPONENT.toml) — SigmaOS component metadata
- [STATUS.md](../STATUS.md) — component status and agent notes

## Debian-track readiness

Ships as a `sigmaos-*` `.deb` in the `trixie-sigmaos` apt overlay
(`scripts/build-deb.sh`, `deb-lintian` CI gate). Open release gates —
signed publish via `SigmaOS-pkgs-deb`, HTTPS hosting via
`SIGMAOS_DEB_REPO_URL`, installed-system `apt install` +
piuparts/autopkgtest verification — are tracked in `STATUS.md`
"Debian-track readiness". Fleet release checklist: SigmaOS-meta
`STATUS.md` "Debian-edition readiness".

## Maintenance & R&D (Debian-like stability)

- Track Debian `debsums` stable releases and backport safe integrity-check semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every `debsums` option vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run `debsums` differential tests (32/32 byte-identical cases) on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: streaming checksum verification with BLAKE3/SHA-256 for faster installed-file audits on large rootfs trees.
