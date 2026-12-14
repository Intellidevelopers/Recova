use recova_core::{derive, VECTOR};
use std::{hint::black_box, time::Instant};
fn main() {
    let runs = 100;
    let t = Instant::now();
    for i in 0..runs {
        black_box(derive("bitcoin", VECTOR, "", i, 84).unwrap());
    }
    println!(
        "{runs} BIP39 + BIP84 derivations: {:?} total, {:?} per address",
        t.elapsed(),
        t.elapsed() / runs
    );
}
