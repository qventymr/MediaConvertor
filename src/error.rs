//! Errors carry operation and path context without additional crates.

use std::{fmt, io, path::Path};

pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub(crate) enum Error {
    Invalid(String),
    Unsupported(String),
    Unavailable(String),
    Limit(String),
    Cancelled,
    Timeout,
    Io { context: String, source: io::Error },
    System { operation: &'static str, code: i32 },
}

impl Error {
    pub(crate) fn io(operation: &str, path: &Path, source: io::Error) -> Self {
        Self::Io {
            context: format!("{operation}: {}", path.display()),
            source,
        }
    }
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(s) => write!(f, "неверный файл или параметры: {s}"),
            Self::Unsupported(s) => write!(f, "направление не поддерживается: {s}"),
            Self::Unavailable(s) => write!(f, "конвертация отложена: {s}. См. DOWNLOADS.md"),
            Self::Limit(s) => write!(f, "превышен лимит: {s}"),
            Self::Cancelled => f.write_str("операция отменена"),
            Self::Timeout => f.write_str("истекло время конвертации"),
            Self::Io { context, source } => write!(f, "{context}: {source}"),
            Self::System { operation, code } => {
                write!(f, "{operation}: ошибка Windows 0x{:08X}", *code as u32)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
