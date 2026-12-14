# Local verification

The Windows x86-64 build was exercised with public Ethereum PBKDF2 and go-ethereum scrypt fixtures, the Trezor BIP39 seed vector, a Bitcoin BIP84 address, an Ethereum derivation vector and per-network derivation/validation round trips. The reference fixtures and round trips provide different levels of interoperability evidence.

The local optimized benchmark computed 100 BIP39 seeds and BIP84 receiving addresses in 1.293 seconds (12.93 ms per address). It includes mnemonic processing and seed derivation on each iteration. System load affects the measurement.

## Dependency audit

The patched lockfile uses curve25519-dalek 5.1.0 and lru 0.18.5. Upgrading Ratatui removed paste. These changes resolve RUSTSEC-2026-0620, RUSTSEC-2026-0002, RUSTSEC-2026-0253 and RUSTSEC-2024-0436.

On Windows, cargo-audit 0.23.0 refreshed the RustSec database and crates.io index, loaded 1,645 advisories at database revision 7cd1422, and scanned 202 dependencies. The audit exited successfully with warnings treated as errors. Repeat this check against the current database before each release.

## Cross-platform and offline verification

The release workflow runs formatting, Clippy, workspace tests and release builds with a locked dependency graph on Windows, Linux and macOS. After fetching dependencies, Cargo operates in offline mode. The Linux job additionally runs the tests, executable self-test and public keystore inspection inside a network namespace without external connectivity. The workflow stores platform archives and SHA-256 checksums as build artifacts.

[Verification run for the dependency changes](https://github.com/Intellidevelopers/Recova/actions/runs/49408415632)

The settings menu persists the report format. Worker count and KDF memory are per-command limits. The dashboard uses static ASCII and supports disabling color. Verification includes synthetic parser mutation checks and a stdin fuzzing entry point. An extended coverage-guided fuzzing campaign remains outstanding.
