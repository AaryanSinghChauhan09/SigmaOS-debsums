# SigmaOS-debsums

debsums-compatible verification of installed package files against the MD5
sums recorded by the package manager.

- **Category:** system / package integrity
- **Language:** Rust
- **Provides:** `debsums`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Behaviour

Checks files installed by Debian packages against
`/var/lib/dpkg/info/<package>.md5sums`, honouring conffiles, diversions,
dpkg `--path-exclude`/`--path-include` rules, localepurge, prelink, and
`Replaces`-based file ownership. Exit status accumulates per-file and
per-package failures exactly like the reference tool.

## Build & Test

```sh
cargo build
cargo test
```

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
