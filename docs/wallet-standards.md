# Address and path conventions

Bitcoin and bitcoin-testnet use BIP44 legacy, BIP49 nested SegWit, BIP84 native SegWit and BIP86 Taproot. Account 0 and external chain 0 are selected. Litecoin and Dogecoin support BIP44 P2PKH mainnet. Tron uses coin 195 and Base58Check. Ethereum, BSC, Polygon, Avalanche C-Chain, Arbitrum, Optimism and Base share the Ethereum coin-60 convention and EIP-55 mixed-case checks. Address encoding cannot identify a particular EVM chain. Solana uses SLIP-0010 hardened Ed25519 at m/44'/501'/INDEX'/0'. Solana addresses do not identify a cluster.

BIP39 provides normalized mnemonic input and optional passphrases. Seed validation does not identify a wallet owner. Other account, change and legacy wallet-specific path conventions are outside the current search.
