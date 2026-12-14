# Using RECOVA

## Install and check your copy

Run `npm install --global @intellidevelopers/recova@1.0.0` on Windows x64, Linux x64 with glibc, or Apple Silicon macOS. The npm package includes the native binaries. After installation, commands run offline. You can also extract a standalone archive and run its executable directly (`./recova` on Linux or macOS, `.\recova.exe` on Windows).

```sh
recova --version
recova doctor
recova
```

The first command should print version 1.0.0. The second runs a cryptographic self-test. The last opens the keyboard menu. Use the arrow keys to navigate, Enter to select, and Esc to leave the dashboard. Run `recova recover` to start directly with guided recovery.

## Check a phrase and locate a receiving address

On a trusted terminal, run the following commands with your own material. Enter the phrase only when RECOVA opens its hidden prompt. Supply the exact BIP39 passphrase with the optional hidden prompt if your original wallet used one.

```sh
recova mnemonic validate
recova derive bitcoin --purpose 84 --index 0
recova chains
recova address verify bitcoin YOUR_KNOWN_RECEIVING_ADDRESS --count 20
```

Replace the last command's address with one recorded independently from your wallet. Add `--passphrase` to both derivation and verification when applicable. A match reports the path. A mismatch means the selected paths and indices were exhausted. To check only the syntax of a public Ethereum address, try this public example:

```sh
recova address validate ethereum 0x9858EfFD232B4033E47d90003D41EC34EcaEda94
```

## Inspect a backup and save a report

```sh
recova wallet inspect "my-keystore.json"
recova wallet unlock "my-keystore.json"
recova wallet inspect "my-keystore.json" --format json > inspection.json
```

Replace the example filename with your backup path. Inspection reads its format. Unlock prompts for the password of a supported Ethereum Web3 v3 keystore and reports authentication and a redacted address. Use a separate output filename for the report.

## Command reference

Start with `recova doctor` to exercise the English BIP39 and EVM derivation vector. `recova recover` asks what material is available. A valid checksum means the phrase satisfies the wordlist and checksum rules. To identify a wallet, compare its derived public address with an independently known address.

| Command | Purpose |
|---|---|
| recova mnemonic validate | Check word count, list and checksum |
| recova wallet inspect FILE | Inspect a local backup read-only |
| recova wallet unlock FILE | Authenticate a v3 keystore and display a redacted derived address |
| recova derive NETWORK | Show the full public address at one selected path |
| recova address validate NETWORK ADDRESS | Validate encoding in the selected network context |
| recova address verify NETWORK ADDRESS | Compare addresses, stopping at the first match |
| recova chains / recova standards | List network identifiers or supported standards |
| recova config | Display the default output format |
| recova config set json / recova config reset | Change or reset the default format |
| recova completions powershell | Write a completion script to stdout |

Use `--passphrase` with derive or verify for a nonempty BIP39 passphrase. Each passphrase produces a different seed. Use `--count N` with verify to check indices 0 through N-1, up to 1000 per path family. A mismatch describes only that range. Use `--purpose` and `--index` with derive. Format names are table, text, csv and json. Hidden prompts require a terminal. Use `--non-interactive` to prohibit prompts.

Exit codes are 0 success, 2 invalid input, 3 unsupported, 4 authentication failure, 5 mismatch, 6 file or terminal error, 7 resource limit and 130 cancellation.

For larger searches use `address verify --workers N` to choose one to eight concurrent workers. Use `wallet unlock --memory-mib N` to lower the scrypt work-buffer ceiling. Cooperative cancellation is checked between derived addresses and after a KDF call returns.
