use recova_wallet::inspect;
#[test]
fn truncated_and_mutated_backups_do_not_panic() {
    for base in [
        include_bytes!("../../../fixtures/pbkdf2.json").as_slice(),
        include_bytes!("../../../fixtures/scrypt.json").as_slice(),
        b"BITCOIN_CORE_WALLET_DUMP,1\nformat,sqlite\nchecksum,00\n",
    ] {
        for i in 0..base.len() {
            let _ = inspect(&base[..i]);
            let mut mutated = base.to_vec();
            mutated[i] ^= 0xff;
            assert!(inspect(&mutated).is_err());
        }
    }
}
#[test]
fn reject_unsupported_and_oversized() {
    assert_eq!(inspect(b"{}").unwrap_err().code(), 3);
    assert_eq!(
        inspect(&vec![0; 2 * 1024 * 1024 + 1]).unwrap_err().code(),
        7
    )
}
#[test]
fn electrum_metadata() {
    assert!(
        inspect(br#"{"seed_version":17,"wallet_type":"standard","keystore":{}}"#)
            .unwrap()
            .contains("metadata")
    );
    assert!(inspect(br#"{"seed_version":19,"wallet_type":"standard"}"#).is_err())
}
