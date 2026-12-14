use recova_security::{Error, Result};
use std::sync::atomic::{AtomicBool, Ordering};
static STOP: AtomicBool = AtomicBool::new(false);
pub fn cancel() {
    STOP.store(true, Ordering::Relaxed)
}
pub fn begin() {
    STOP.store(false, Ordering::Relaxed)
}
#[test]
fn cooperative_stop() {
    begin();
    cancel();
    assert!(matches!(check(), Err(Error::Cancel)));
    begin();
    assert!(check().is_ok())
}
pub fn check() -> Result<()> {
    if STOP.load(Ordering::Relaxed) {
        Err(Error::Cancel)
    } else {
        Ok(())
    }
}
pub fn count(n: u32) -> Result<std::ops::Range<u32>> {
    if !(1..=1000).contains(&n) {
        return Err(Error::Limit);
    }
    Ok(0..n)
}
#[test]
fn bounds() {
    assert!(count(0).is_err());
    assert!(count(1001).is_err())
}
