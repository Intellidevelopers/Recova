use std::{
    fs,
    process::{Command, Output},
};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_recova"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn inspect_read_only() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("wallet");
    let data = include_bytes!("../../../fixtures/pbkdf2.json");
    fs::write(&p, data).unwrap();
    let out = run(&["wallet", "inspect", p.to_str().unwrap(), "--format", "json"]);
    assert!(out.status.success());
    assert!(serde_json::from_slice::<serde_json::Value>(&out.stdout).is_ok());
    assert_eq!(data.as_slice(), fs::read(p).unwrap());
}
#[test]
fn sanitized() {
    let out = run(&["mnemonic", "validate", "synthetic-sensitive-input"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(!String::from_utf8(out.stderr)
        .unwrap()
        .contains("synthetic-sensitive-input"));
}
#[test]
fn bad_address() {
    assert_eq!(
        run(&["address", "validate", "bitcoin", "invalid"])
            .status
            .code(),
        Some(2)
    );
}
#[test]
fn scripts() {
    for shell in ["bash", "powershell", "fish", "zsh"] {
        let out = run(&["completions", shell]);
        assert!(out.status.success());
        assert!(out.stdout.len() > 100);
    }
}
