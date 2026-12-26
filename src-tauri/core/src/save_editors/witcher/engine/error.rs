use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    BadMagic,
    Truncated(String),
    Lz4 { chunk: usize, msg: String },
    TableOverflow { count: usize, needed: usize, data_start: usize },
    Payload(String),
    /// A layout nobody has described yet. Never guess past this.
    Unverified(String),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic => out.write_str("not a save of The Witcher 3"),
            Self::Truncated(what) => write!(out, "the file ends too early: {what}"),
            Self::Lz4 { chunk, msg } => write!(out, "part {chunk} of the file cannot be unpacked: {msg}"),
            Self::TableOverflow { count, needed, data_start } => write!(out, "{count} parts need {needed} bytes and only {data_start} are free"),
            Self::Payload(what) | Self::Unverified(what) => out.write_str(what),
        }
    }
}

impl std::error::Error for Error {}
