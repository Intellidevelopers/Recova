use bitcoin::{
    bip32::{DerivationPath, Xpriv},
    hashes::{hash160, Hash},
    secp256k1::{PublicKey, Secp256k1, SecretKey},
    Address, CompressedPublicKey, Network,
};
use recova_security::{Error, Result};
use std::str::FromStr;
pub const NETWORKS: &[&str] = &[
    "bitcoin",
    "bitcoin-testnet",
    "ethereum",
    "bsc",
    "polygon",
    "avalanche",
    "arbitrum",
    "optimism",
    "base",
    "solana",
    "litecoin",
    "dogecoin",
    "tron",
];
fn evm(n: &str) -> bool {
    matches!(
        n,
        "ethereum" | "bsc" | "polygon" | "avalanche" | "arbitrum" | "optimism" | "base"
    )
}
fn btc(n: &str) -> Network {
    if n == "bitcoin-testnet" {
        Network::Testnet
    } else {
        Network::Bitcoin
    }
}
fn prefix(n: &str) -> u8 {
    match n {
        "tron" => 65,
        "litecoin" => 48,
        _ => 30,
    }
}
fn base58(n: &str, p: &[u8]) -> String {
    let mut b = vec![prefix(n)];
    b.extend_from_slice(p);
    bs58::encode(b).with_check().into_string()
}
pub fn from_secret(key: &[u8]) -> Result<String> {
    let s = SecretKey::from_slice(key).map_err(|_| Error::Invalid)?;
    let p = PublicKey::from_secret_key(&Secp256k1::new(), &s);
    Ok(recova_crypto::evm(&p.serialize_uncompressed()[1..]))
}
pub fn validate(n: &str, a: &str) -> Result<()> {
    if a.len() > 128 || !a.is_ascii() {
        return Err(Error::Invalid);
    }
    let ok = if evm(n) {
        let s = a.strip_prefix("0x").ok_or(Error::Invalid)?;
        if s.len() != 40 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
            false
        } else {
            let h = hex::encode(recova_crypto::keccak(s.to_ascii_lowercase().as_bytes()));
            s == s.to_lowercase()
                || s == s.to_uppercase()
                || s.bytes().zip(h.bytes()).all(|(c, v)| {
                    !c.is_ascii_alphabetic() || (c.is_ascii_uppercase() == (v >= b'8'))
                })
        }
    } else {
        match n {
            "bitcoin" | "bitcoin-testnet" => Address::from_str(a)
                .and_then(|x| x.require_network(btc(n)))
                .is_ok(),
            "solana" => bs58::decode(a).into_vec().is_ok_and(|b| b.len() == 32),
            "litecoin" | "dogecoin" | "tron" => bs58::decode(a)
                .with_check(Some(prefix(n)))
                .into_vec()
                .is_ok_and(|b| b.len() == 21),
            _ => return Err(Error::Unsupported),
        }
    };
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid)
    }
}
pub fn purposes(n: &str) -> &'static [u32] {
    if matches!(n, "bitcoin" | "bitcoin-testnet") {
        &[84, 44, 49, 86]
    } else {
        &[44]
    }
}
pub fn derive(n: &str, seed: &[u8], purpose: u32, i: u32) -> Result<(String, String)> {
    if !purposes(n).contains(&purpose) || i >= 0x80000000 {
        return Err(Error::Invalid);
    }
    if n == "solana" {
        let k = recova_crypto::slip10(seed, &[44, 501, i, 0]);
        let pk = ed25519_dalek::SigningKey::from_bytes(&k).verifying_key();
        return Ok((
            format!("m/44'/501'/{i}'/0'"),
            bs58::encode(pk.as_bytes()).into_string(),
        ));
    }
    let coin = match n {
        "bitcoin" => 0,
        "bitcoin-testnet" => 1,
        "litecoin" => 2,
        "dogecoin" => 3,
        "tron" => 195,
        x if evm(x) => 60,
        _ => return Err(Error::Unsupported),
    };
    let path = format!("m/{purpose}'/{coin}'/0'/0/{i}");
    let secp = Secp256k1::new();
    let root = Xpriv::new_master(btc(n), seed).map_err(|_| Error::Invalid)?;
    let child = root
        .derive_priv(
            &secp,
            &DerivationPath::from_str(&path).map_err(|_| Error::Invalid)?,
        )
        .map_err(|_| Error::Invalid)?;
    let p = PublicKey::from_secret_key(&secp, &child.private_key);
    let cp = CompressedPublicKey(p);
    let a = match n {
        "litecoin" | "dogecoin" => base58(n, &hash160::Hash::hash(&p.serialize()).to_byte_array()),
        "tron" => base58(
            n,
            &recova_crypto::keccak(&p.serialize_uncompressed()[1..])[12..],
        ),
        x if evm(x) => recova_crypto::evm(&p.serialize_uncompressed()[1..]),
        _ => match purpose {
            44 => Address::p2pkh(cp, btc(n)),
            49 => Address::p2shwpkh(&cp, btc(n)),
            84 => Address::p2wpkh(&cp, btc(n)),
            86 => Address::p2tr(&secp, p.x_only_public_key().0, None, btc(n)),
            _ => return Err(Error::Invalid),
        }
        .to_string(),
    };
    Ok((path, a))
}
pub fn equal(n: &str, a: &str, b: &str) -> bool {
    if evm(n) {
        a.eq_ignore_ascii_case(b)
    } else if matches!(n, "bitcoin" | "bitcoin-testnet") {
        Address::from_str(a).ok() == Address::from_str(b).ok()
    } else {
        a == b
    }
}
