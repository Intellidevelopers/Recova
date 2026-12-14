# Local verification

The Windows x86-64 build was exercised with public Ethereum PBKDF2 and go-ethereum scrypt fixtures, the Trezor BIP39 seed vector, a Bitcoin BIP84 address, an Ethereum derivation vector and per-network derivation/validation round trips. The reference fixtures and round trips provide different levels of interoperability evidence.

The local optimized benchmark computed 100 BIP39 seeds and BIP84 receiving addresses in 1.293 seconds (12.93 ms per address). It includes mnemonic processing and seed derivation on each iteration. System load affects the measurement.

A local version-range comparison against RustSec advisory database revision 7cd1422 covered 190 locked packages. It found RUSTSEC-2026-0620 for curve25519-dalek 4.1.3, RUSTSEC-2026-0002 and RUSTSEC-2026-0253 for lru 0.12.5, and RUSTSEC-2024-0436 for paste 1.0.15. The curve advisory concerns the AVX-512 backend, which requires nightly for this version. The lru findings concern panic safety and paste is unmaintained. Dependency remediation and a full cargo-audit run remain release gates. Installing the auditor locally encountered registry DNS failures.

The local validation used Cargo offline mode. Network-namespace isolation and macOS/Linux execution are configured in CI and require a hosted run. The current settings menu persists the report format. Worker count and KDF memory are per-command limits. The dashboard uses static ASCII and supports disabling color. Verification includes synthetic parser mutation checks and a stdin fuzzing entry point. An extended coverage-guided fuzzing campaign remains outstanding.
