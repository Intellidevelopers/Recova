use recova_wallet::{inspect, unlock};
const PB: &[u8] = include_bytes!("../../../fixtures/pbkdf2.json");
const SC: &[u8] = include_bytes!("../../../fixtures/scrypt.json");
#[test]
fn ethereum_vectors() {
    for (data, password, address) in [
        (
            PB,
            "testpassword",
            "0x008aeeda4d805471df9b2a5b0f38a0c3bcba786b",
        ),
        (SC, "", "0x45dea0fb0bba44f4fcf290bba71fd57d7117cbb8"),
    ] {
        assert!(inspect(data).is_ok());
        assert_eq!(unlock(data, password).unwrap().to_lowercase(), address);
    }
}
#[test]
fn wrong_password() {
    assert_eq!(unlock(PB, "incorrect").unwrap_err().code(), 4)
}
#[test]
fn limits() {
    let mut v: serde_json::Value = serde_json::from_slice(SC).unwrap();
    v["crypto"]["kdfparams"]["n"] = u32::MAX.into();
    assert_eq!(
        inspect(&serde_json::to_vec(&v).unwrap())
            .unwrap_err()
            .code(),
        7
    );
}
#[test]
fn solana() {
    let key = ed25519_dalek::SigningKey::from_bytes(&[1; 32]);
    let mut raw = key.to_keypair_bytes();
    assert!(inspect(&serde_json::to_vec(&raw[..]).unwrap()).is_ok());
    raw[40] ^= 1;
    assert!(inspect(&serde_json::to_vec(&raw[..]).unwrap()).is_err());
}
