# SigmaOS-debsums

debsums-compatible check of installed package files against dpkg md5sums metadata

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `debsums`, `sigmaos-debsums`
- **Depends on:** none declared
- **Test evidence:** `cargo test; tests/build-deb.sh: dpkg-deb pack + --help`
- **Next milestone:** --generate md5sums authoring for .deb archives

## Overview

debsums-compatible verification of installed package files against the MD5
sums recorded by the package manager.

- **Category:** system / package integrity
- **Language:** Rust
- **Provides:** `debsums`, `sigmaos-debsums`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Behaviour

Checks files installed by Debian packages against
`/var/lib/dpkg/info/<package>.md5sums`, honouring conffiles, diversions,
dpkg `--path-exclude`/`--path-include` rules, localepurge, prelink, and
`Replaces`-based file ownership. Exit status accumulates per-file and
per-package failures exactly like the reference tool.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-debsums_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS Debian
overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The binary
installs as `/usr/bin/sigmaos-debsums` — deliberately **not**
`/usr/bin/debsums` — so it cannot collide with the Debian `debsums`
package. `tests/build-deb.sh` verifies the package. Flags:
`--debug`, `--output=DIR`, `--version=VER` (default `0.1.0-1` from
`Cargo.toml`).

## Build & Test

```sh
cargo build
cargo test
```

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## What's next

- Declared next milestone: --generate md5sums authoring for .deb archives
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-debsums)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
