# RECOVA

```text
██████╗ ███████╗ ██████╗ ██████╗ ██╗   ██╗ █████╗ 
██╔══██╗██╔════╝██╔════╝██╔═══██╗██║   ██║██╔══██╗
██████╔╝█████╗  ██║     ██║   ██║██║   ██║███████║
██╔══██╗██╔══╝  ██║     ██║   ██║╚██╗ ██╔╝██╔══██║
██║  ██║███████╗╚██████╗╚██████╔╝ ╚████╔╝ ██║  ██║
╚═╝  ╚═╝╚══════╝ ╚═════╝ ╚═════╝   ╚═══╝  ╚═╝  ╚═╝
```

An offline Rust terminal toolkit for checking wallet material you own. Start with a recovery phrase, a backup file, or a public address you already know. RECOVA can check a phrase checksum, identify a matching derivation path, inspect a backup, or authenticate a supported encrypted keystore. It cannot determine live balances or transaction history.

**Author** · [Adeagbo Josiah](https://github.com/intellidevelopers) · MIT

### Install and run

Install the bundled executable globally with Node.js 18 or later on Windows x64, Linux x64 (glibc), or Apple Silicon macOS:

```sh
npm install --global @intellidevelopers/recova@1.0.0
recova doctor
recova
```

Standalone downloads and SHA-256 checksums are available on the [v1.0.0 release page](https://github.com/Intellidevelopers/Recova/releases/tag/v1.0.0). See the [command guide](https://github.com/Intellidevelopers/Recova/releases/download/v1.0.0/user-guide.md) for a first walkthrough.

From this source directory with stable Rust and a native C toolchain installed:

```sh
cargo install --locked --path crates/cli
recova
```

Use arrows and Enter in the interactive menu. Escape returns from selection. For scripts and quick checks:

```sh
recova doctor
recova recover
recova mnemonic validate
recova wallet inspect fixtures/pbkdf2.json --format json
recova wallet unlock fixtures/pbkdf2.json
recova derive bitcoin --purpose 84 --index 0
recova address verify ethereum 0x9858EfFD232B4033E47d90003D41EC34EcaEda94
recova --help
```

The example keystore uses Ethereum's public test password `testpassword`. Never deposit funds at public test-vector addresses. Enter your own secrets only at the hidden local prompt on a trusted machine. The executable has no configured network services, telemetry or update checks. Initial dependency acquisition uses the network.

Windows, Linux and macOS are CI targets. See [user guide](docs/user-guide.md), [wallet compatibility](docs/supported-wallets.md), [standards](docs/wallet-standards.md), [threat model](docs/threat-model.md) and [offline build](docs/offline-build.md).
