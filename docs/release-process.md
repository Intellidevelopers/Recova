# Release preparation

Run the three-platform workflow and advisory audit. Review failures and distribution licenses, repeat the public-vector checks, and exercise menu navigation and cancellation in an actual terminal on each platform. Verify archives using their adjacent SHA-256 files. CI uploads build artifacts for review. Publication requires separate maintainer approval.

Generate shell completions with recova completions SHELL. Generate an inventory of pinned package versions and declared licenses with cargo metadata --locked --format-version 1. Retain it with the corresponding build.
