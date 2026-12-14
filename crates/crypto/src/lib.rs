use hmac::{Hmac, Mac};
use sha2::Sha512;
use sha3::{Digest, Keccak256};
use zeroize::Zeroizing;
pub fn keccak(data: &[u8]) -> [u8; 32] {
    Keccak256::digest(data).into()
}
pub fn evm(public: &[u8]) -> String {
    let h = keccak(public);
    let lower = hex::encode(&h[12..]);
    let hash = hex::encode(keccak(lower.as_bytes()));
    let mut out = String::from("0x");
    for (c, n) in lower.chars().zip(hash.bytes()) {
        out.push(if n >= b'8' { c.to_ascii_uppercase() } else { c })
    }
    out
}
pub fn slip10(seed: &[u8], indices: &[u32]) -> Zeroizing<[u8; 32]> {
    fn mac(key: &[u8], pieces: &[&[u8]]) -> Zeroizing<[u8; 64]> {
        let mut m =
            <Hmac<Sha512> as Mac>::new_from_slice(key).expect("HMAC accepts any key length");
        for p in pieces {
            m.update(p)
        }
        Zeroizing::new(m.finalize().into_bytes().into())
    }
    let mut node = mac(b"ed25519 seed", &[seed]);
    for i in indices {
        node = mac(
            &node[32..],
            &[&[0], &node[..32], &(i | 0x80000000).to_be_bytes()],
        )
    }
    Zeroizing::new(node[..32].try_into().expect("32 byte slice"))
}
