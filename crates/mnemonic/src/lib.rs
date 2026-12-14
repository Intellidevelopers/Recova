use bip39::{Language, Mnemonic};
use recova_security::{Error, Result, Zeroizing};
pub fn parse(s: &str) -> Result<Mnemonic> {
    if s.len() > 4096 {
        return Err(Error::Limit);
    }
    Mnemonic::parse(s).map_err(|e| match e {
        bip39::Error::UnknownWord(i) => Error::Word(i + 1),
        _ => Error::Invalid,
    })
}
pub fn seed(m: &Mnemonic, p: &str) -> Zeroizing<[u8; 64]> {
    Zeroizing::new(m.to_seed(p))
}
#[test]
fn checksum() {
    assert!(parse("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").is_ok());
    assert!(parse(&["abandon"; 12].join(" ")).is_err())
}
pub fn languages() -> usize {
    Language::ALL.len()
}
