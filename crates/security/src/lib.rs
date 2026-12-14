use std::{
    fs::{self, File},
    io::{self, IsTerminal, Read},
    path::Path,
};
pub use zeroize::Zeroizing;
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
    let f = File::open(path).map_err(|_| Error::Io)?;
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
