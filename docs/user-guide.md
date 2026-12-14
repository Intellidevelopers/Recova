# Using RECOVA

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
