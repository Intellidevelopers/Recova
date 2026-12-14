use std::{
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Read},
    path::Path,
};
/// Clears the owned buffer on drop and redacts it in diagnostic formatting.
pub struct Zeroizing<T: zeroize::Zeroize>(zeroize::Zeroizing<T>);
impl<T: zeroize::Zeroize> Zeroizing<T> {
    pub fn new(value: T) -> Self {
        Self(zeroize::Zeroizing::new(value))
    }
}
impl<T: zeroize::Zeroize> std::ops::Deref for Zeroizing<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T: zeroize::Zeroize> std::ops::DerefMut for Zeroizing<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
impl<T: zeroize::Zeroize> std::fmt::Debug for Zeroizing<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[redacted]")
    }
}
#[test]
fn redaction() {
    assert_eq!(
        format!("{:?}", Zeroizing::new(String::from("fixture-secret"))),
        "[redacted]"
    )
}
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid input. Check the selected network, format and values.")]
    Invalid,
    #[error("Unsupported format or version.")]
    Unsupported,
    #[error("Keystore authentication failed.")]
    Auth,
    #[error("Known address did not match within the selected paths.")]
    Mismatch,
    #[error("Unable to access a local file or terminal.")]
    Io,
    #[error("Input or requested work exceeds the resource limit.")]
    Limit,
    #[error("Operation cancelled.")]
    Cancel,
    #[error("Unknown mnemonic word at position {0}.")]
    Word(usize),
}
pub type Result<T> = std::result::Result<T, Error>;
impl Error {
    pub fn code(&self) -> u8 {
        match self {
            Self::Invalid | Self::Word(_) => 2,
            Self::Unsupported => 3,
            Self::Auth => 4,
            Self::Mismatch => 5,
            Self::Io => 6,
            Self::Limit => 7,
            Self::Cancel => 130,
        }
    }
}
pub fn secret(label: &str) -> Result<Zeroizing<String>> {
    if !io::stdin().is_terminal() {
        return Err(Error::Io);
    }
    let s = Zeroizing::new(rpassword::prompt_password(label).map_err(|_| Error::Io)?);
    if s.len() > 4096 {
        return Err(Error::Limit);
    }
    Ok(s)
}
pub fn read_file(path: &Path) -> Result<Zeroizing<Vec<u8>>> {
    const MAX: u64 = 2 * 1024 * 1024;
    let m = fs::symlink_metadata(path).map_err(|_| Error::Io)?;
    if !m.is_file() {
        return Err(Error::Invalid);
    }
    if m.len() > MAX {
        return Err(Error::Limit);
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x00200000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let f = options.open(path).map_err(|_| Error::Io)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if f.metadata().map_err(|_| Error::Io)?.file_attributes() & 0x400 != 0 {
            return Err(Error::Invalid);
        }
    }
    if !f.metadata().map_err(|_| Error::Io)?.is_file() {
        return Err(Error::Invalid);
    }
    let mut b = Zeroizing::new(Vec::new());
    f.take(MAX + 1).read_to_end(&mut b).map_err(|_| Error::Io)?;
    if b.len() as u64 > MAX {
        return Err(Error::Limit);
    }
    Ok(b)
}
