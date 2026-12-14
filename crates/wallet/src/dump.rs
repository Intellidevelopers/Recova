use recova_security::{Error, Result};
use sha2::{Digest, Sha256};
pub fn inspect(data: &[u8]) -> Result<&'static str> {
    let text = std::str::from_utf8(data).map_err(|_| Error::Invalid)?;
    let (records, checksum) = text.rsplit_once("\nchecksum,").ok_or(Error::Invalid)?;
    let mut lines = records.lines();
    if lines.next() != Some("BITCOIN_CORE_WALLET_DUMP,1") {
        return Err(Error::Unsupported);
    }
    let format = match lines.next() {
        Some("format,sqlite") => "Bitcoin Core v1 SQLite dump",
        Some("format,bdb") => "Bitcoin Core v1 Berkeley DB dump",
        _ => return Err(Error::Unsupported),
    };
    for line in lines {
        let (k, v) = line.split_once(',').ok_or(Error::Invalid)?;
        for s in [k, v] {
            if !s.len().is_multiple_of(2) || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(Error::Invalid);
            }
        }
    }
    let digest = Sha256::digest(Sha256::digest(&data[..records.len() + 1]));
    if !hex::encode(digest).eq_ignore_ascii_case(checksum.strip_suffix('\n').unwrap_or(checksum)) {
        return Err(Error::Invalid);
    }
    Ok(format)
}
#[test]
fn checksum() {
    let input = "BITCOIN_CORE_WALLET_DUMP,1\nformat,sqlite\n01,02\n";
    let sum = hex::encode(Sha256::digest(Sha256::digest(input.as_bytes())));
    let data = format!("{input}checksum,{sum}\n");
    assert!(inspect(data.as_bytes()).is_ok());
    assert!(inspect(data.replace("01,02", "01,03").as_bytes()).is_err())
}
