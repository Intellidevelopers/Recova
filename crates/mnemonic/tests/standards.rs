use bip39::{Language, Mnemonic};
use recova_mnemonic::{parse, seed};
#[test]
fn trezor_seed() {
    let phrase="abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let m = parse(phrase).unwrap();
    let expected="c55257c360c07c72029aebc1b53c05ed0362ada38ead3e3e9efa3708e53495531f09a6987599d18264c1e1c92f2cf141630c7a3c4ab7c81b2f001698e7463b04";
    let actual = seed(&m, "TREZOR")
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect::<String>();
    assert_eq!(actual, expected);
}
#[test]
fn standard_lengths() {
    for len in [16, 20, 24, 28, 32] {
        for byte in 0..16 {
            let m = Mnemonic::from_entropy_in(Language::English, &vec![byte; len]).unwrap();
            assert_eq!(parse(&m.to_string()).unwrap().word_count(), m.word_count());
        }
    }
}
