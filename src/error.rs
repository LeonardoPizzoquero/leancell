use std::fmt;

/// What can go wrong.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The file could not be read or written.
    Io(std::io::Error),
    /// The file is damaged, or it is not a workbook.
    Zip(zip::result::ZipError),
    /// A kind of file that cannot be made smaller.
    Unsupported(String),
    /// The result did not read back the same. The original was not touched.
    Mismatch(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => e.fmt(f),
            Error::Zip(e) => write!(f, "this is not a workbook that can be opened: {e}"),
            Error::Unsupported(why) => write!(f, "this file cannot be made smaller: {why}"),
            Error::Mismatch(part) => write!(f, "the result is not the same as the original ({part})"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<zip::result::ZipError> for Error {
    fn from(e: zip::result::ZipError) -> Self {
        Error::Zip(e)
    }
}
