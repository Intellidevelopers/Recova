# Offline builds

Install the Rust toolchain and native C compiler for the intended target. On a connected machine, run `cargo fetch --locked`. With the cache available, run `cargo build --release --locked --offline` and `cargo test --workspace --offline --locked`.

For transfer to a machine without a Cargo cache, run `cargo vendor --locked vendor` and save the source replacement settings it prints into .cargo/config.toml. Transfer the workspace, lockfile, settings and vendor directory. Install the same Rust toolchain and target SDK locally before disconnecting. Cargo offline mode restricts Cargo network access. OS-level network isolation requires a separate execution check.
