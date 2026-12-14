//! Feed one mutated backup on stdin. Suitable for process-based fuzzers.
use std::io::{self, Read};
fn main() {
    let mut b = Vec::new();
    if io::stdin()
        .take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut b)
        .is_ok()
    {
        let _ = recova_wallet::inspect(&b);
    }
}
