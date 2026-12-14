# Backup compatibility

| Input | Evidence returned |
|---|---|
| Ethereum Web3 Secret Storage v3 JSON | AES-128-CTR, 32-byte ciphertext, scrypt or PBKDF2-HMAC-SHA256. Unlock verifies the MAC, decrypts in memory and compares any embedded address. |
| Bitcoin Core wallet dump v1 | Text exports marked sqlite or bdb. Validates hex records and double-SHA256 file checksum. Raw wallet.dat databases require an export from Bitcoin Core. |
| Electrum standard JSON with seed_version 17 | Recognizes wallet type, version and keystore object. Metadata inspection only. |
| Solana CLI JSON keypair | A 64-integer byte array with a public half that matches the Ed25519 seed. |

Files are limited to 2 MiB. The original path is opened for reading. Cipher and KDF parameters outside the supported bounds are rejected. Format recognition alone does not establish spendability.
