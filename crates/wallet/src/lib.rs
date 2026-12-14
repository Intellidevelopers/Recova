use ctr::cipher::{KeyIvInit, StreamCipher};
use recova_security::{Error, Result, Zeroizing};
use serde_json::Value;
use subtle::ConstantTimeEq;
fn bytes(v: &Value, len: usize) -> Result<Zeroizing<Vec<u8>>> {
    let s = v.as_str().ok_or(Error::Invalid)?;
    if s.len() != len * 2 {
        return Err(Error::Invalid);
    }
    Ok(Zeroizing::new(hex::decode(s).map_err(|_| Error::Invalid)?))
}
fn number(v: &Value) -> Result<u32> {
    v.as_u64()
        .and_then(|x| x.try_into().ok())
        .ok_or(Error::Invalid)
}
struct Store {
    ct: Zeroizing<Vec<u8>>,
    iv: Zeroizing<Vec<u8>>,
    mac: Zeroizing<Vec<u8>>,
    salt: Zeroizing<Vec<u8>>,
    work: Work,
}
enum Work {
    Pbk(u32),
    Scrypt(scrypt::Params),
}
fn store(v: &Value) -> Result<Store> {
    if v["version"] != 3 {
        return Err(Error::Unsupported);
    }
    let c = v.get("crypto").or(v.get("Crypto")).ok_or(Error::Invalid)?;
    if c["cipher"] != "aes-128-ctr" {
        return Err(Error::Unsupported);
    }
    let k = &c["kdfparams"];
    if k["dklen"] != 32 {
        return Err(Error::Invalid);
    }
    let sl = k["salt"].as_str().ok_or(Error::Invalid)?.len();
    if !(2..=128).contains(&sl) {
        return Err(Error::Invalid);
    }
    let work = match c["kdf"].as_str() {
        Some("pbkdf2") => {
            if k["prf"] != "hmac-sha256" {
                return Err(Error::Unsupported);
            }
            let rounds = number(&k["c"])?;
            if !(1..=2_000_000).contains(&rounds) {
                return Err(Error::Limit);
            }
            Work::Pbk(rounds)
        }
        Some("scrypt") => {
            let n = number(&k["n"])?;
            let r = number(&k["r"])?;
            let p = number(&k["p"])?;
            if n < 2
                || !n.is_power_of_two()
                || r == 0
                || p == 0
                || u64::from(n) * u64::from(r) > 2_097_152
                || u64::from(n) * u64::from(r) * u64::from(p) > 4_194_304
            {
                return Err(Error::Limit);
            }
            Work::Scrypt(
                scrypt::Params::new(n.ilog2() as u8, r, p, 32).map_err(|_| Error::Invalid)?,
            )
        }
        _ => return Err(Error::Unsupported),
    };
    Ok(Store {
        ct: bytes(&c["ciphertext"], 32)?,
        iv: bytes(&c["cipherparams"]["iv"], 16)?,
        mac: bytes(&c["mac"], 32)?,
        salt: bytes(&k["salt"], sl / 2)?,
        work,
    })
}
fn json(data: &[u8]) -> Result<Value> {
    serde_json::from_slice(data).map_err(|_| Error::Invalid)
}
pub fn inspect(data: &[u8]) -> Result<&'static str> {
    if data.len() > 2 * 1024 * 1024 {
        return Err(Error::Limit);
    }
    if data.starts_with(b"BITCOIN_CORE_WALLET_DUMP,") {
        return dump::inspect(data);
    }
    let v = json(data)?;
    if v.is_array() {
        let raw: Zeroizing<Vec<u8>> =
            Zeroizing::new(serde_json::from_value(v).map_err(|_| Error::Invalid)?);
        let k: &[u8; 64] = raw.as_slice().try_into().map_err(|_| Error::Invalid)?;
        ed25519_dalek::SigningKey::from_keypair_bytes(k).map_err(|_| Error::Invalid)?;
        return Ok("Solana Ed25519 keypair (64 bytes)");
    }
    if v.get("version").is_some() {
        store(&v)?;
        return Ok("Ethereum Web3 Secret Storage v3");
    }
    if v["seed_version"] == 17 && v["wallet_type"] == "standard" && v["keystore"].is_object() {
        return Ok("Electrum standard JSON, seed version 17 (metadata only)");
    }
    Err(Error::Unsupported)
}
mod dump;
pub fn unlock(data: &[u8], password: &str) -> Result<String> {
    unlock_limited(data, password, 512)
}
pub fn unlock_limited(data: &[u8], password: &str, memory_mib: u32) -> Result<String> {
    if data.len() > 2 * 1024 * 1024 || !(1..=512).contains(&memory_mib) {
        return Err(Error::Limit);
    }
    let v = json(data)?;
    let mut s = store(&v)?;
    if let Work::Scrypt(params) = &s.work {
        let blocks = (1u64 << params.log_n()) + u64::from(params.p()) + 2;
        if 128 * blocks * u64::from(params.r()) > u64::from(memory_mib) * 1024 * 1024 {
            return Err(Error::Limit);
        }
    }
    let mut dk = Zeroizing::new([0u8; 32]);
    match s.work {
        Work::Pbk(c) => {
            pbkdf2::pbkdf2_hmac::<sha2::Sha256>(password.as_bytes(), &s.salt, c, &mut dk[..])
        }
        Work::Scrypt(p) => scrypt::scrypt(password.as_bytes(), &s.salt, &p, &mut dk[..])
            .map_err(|_| Error::Invalid)?,
    }
    let mut material = Zeroizing::new(Vec::from(&dk[16..]));
    material.extend_from_slice(&s.ct);
    if !bool::from(recova_crypto::keccak(&material).ct_eq(s.mac.as_slice())) {
        return Err(Error::Auth);
    }
    ctr::Ctr128BE::<aes::Aes128>::new_from_slices(&dk[..16], &s.iv)
        .map_err(|_| Error::Invalid)?
        .apply_keystream(&mut s.ct);
    let a = recova_chains::from_secret(&s.ct)?;
    if let Some(expected) = v.get("address") {
        if !expected
            .as_str()
            .is_some_and(|e| e.trim_start_matches("0x").eq_ignore_ascii_case(&a[2..]))
        {
            return Err(Error::Invalid);
        }
    }
    Ok(a)
}
