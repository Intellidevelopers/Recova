pub use recova_chains::{purposes, NETWORKS};
pub use recova_jobs::cancel;
pub use recova_report::{render, row, Report};
use recova_security::{read_file, Error, Result};
use std::path::Path;
pub fn mnemonic(s: &str) -> Result<Report> {
    let m = recova_mnemonic::parse(s)?;
    let mut r = row("checksum", "valid");
    r.insert("language".into(), m.language().to_string());
    r.insert("words".into(), m.word_count().to_string());
    Ok(r)
}
pub fn inspect(p: &Path) -> Result<Report> {
    Ok(row("format", recova_wallet::inspect(&read_file(p)?)?))
}
pub fn unlock(p: &Path, pw: &str) -> Result<Report> {
    let a = recova_wallet::unlock(&read_file(p)?, pw)?;
    let mut r = row("authentication", "verified");
    r.insert("address".into(), recova_report::redact(&a));
    Ok(r)
}
pub fn validate(n: &str, a: &str) -> Result<Report> {
    recova_chains::validate(n, a)?;
    let mut r = row("address format", "valid");
    r.insert("network context".into(), n.into());
    Ok(r)
}
pub fn derive(n: &str, s: &str, p: &str, index: u32, purpose: u32) -> Result<Report> {
    let m = recova_mnemonic::parse(s)?;
    let seed = recova_mnemonic::seed(&m, p);
    let (path, a) = recova_chains::derive(n, &seed[..], purpose, index)?;
    let mut r = row("path", path);
    r.insert("public address".into(), a);
    Ok(r)
}
pub fn verify(n: &str, s: &str, p: &str, a: &str, count: u32) -> Result<Report> {
    let range = recova_jobs::count(count)?;
    recova_chains::validate(n, a)?;
    let m = recova_mnemonic::parse(s)?;
    let seed = recova_mnemonic::seed(&m, p);
    for &purpose in purposes(n) {
        for i in range.clone() {
            recova_jobs::check()?;
            let (path, derived) = recova_chains::derive(n, &seed[..], purpose, i)?;
            if recova_chains::equal(n, &derived, a) {
                let mut r = row("comparison", "match");
                r.insert("path".into(), path);
                return Ok(r);
            }
        }
    }
    Err(Error::Mismatch)
}
pub const VECTOR: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
pub fn doctor() -> Result<Report> {
    let r = derive("ethereum", VECTOR, "", 0, 44)?;
    if r["public address"] != "0x9858EfFD232B4033E47d90003D41EC34EcaEda94" {
        return Err(Error::Invalid);
    }
    let mut r = row("derivation self-test", "passed");
    r.insert("wordlists".into(), recova_mnemonic::languages().to_string());
    Ok(r)
}
#[test]
fn references() {
    doctor().unwrap();
    assert_eq!(
        derive("bitcoin", VECTOR, "", 0, 84).unwrap()["public address"],
        "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"
    );
}
#[test]
fn adapters() {
    for n in NETWORKS {
        let r = derive(n, VECTOR, "", 0, purposes(n)[0]).unwrap();
        validate(n, &r["public address"]).unwrap();
        assert_eq!(
            verify(n, VECTOR, "", &r["public address"], 1).unwrap()["path"],
            r["path"]
        );
    }
}
