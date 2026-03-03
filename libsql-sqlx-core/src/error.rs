use std::borrow::Cow;
use std::error::Error as StdError;
use std::fmt::{self, Display};

use sqlx_core::error::{DatabaseError, ErrorKind};

// SQLite extended error codes for constraint violations.
// See: https://www.sqlite.org/rescode.html
const SQLITE_CONSTRAINT_UNIQUE: i32 = 2067;
const SQLITE_CONSTRAINT_FOREIGNKEY: i32 = 787;
const SQLITE_CONSTRAINT_NOTNULL: i32 = 1299;
const SQLITE_CONSTRAINT_CHECK: i32 = 275;
const SQLITE_CONSTRAINT_PRIMARYKEY: i32 = 1555;

/// A libSQL database error.
///
/// Wraps the underlying `libsql::Error` and implements the SQLx
/// [`DatabaseError`] trait.  When the error originates from a SQLite
/// failure (local or remote), the numeric extended error code is
/// preserved and used for accurate [`ErrorKind`] classification.
#[derive(Debug)]
pub struct LibSqlError {
    message: String,
    /// The SQLite extended error code (if available).
    code: Option<i32>,
}

impl LibSqlError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: None,
        }
    }

    pub fn from_libsql(err: libsql::Error) -> Self {
        let (message, code) = match &err {
            // Local SQLite failure — the code is the extended error code.
            libsql::Error::SqliteFailure(ext_code, msg) => (msg.clone(), Some(*ext_code)),
            // Remote (Hrana) SQLite failure — carries both primary and extended
            // error codes.  Use the extended code for classification.
            libsql::Error::RemoteSqliteFailure(_primary, extended, msg) => {
                (msg.clone(), Some(*extended))
            }
            other => (other.to_string(), None),
        };
        Self { message, code }
    }

    /// Classify an extended SQLite error code into an [`ErrorKind`].
    fn kind_from_code(code: i32) -> ErrorKind {
        match code {
            SQLITE_CONSTRAINT_UNIQUE | SQLITE_CONSTRAINT_PRIMARYKEY => ErrorKind::UniqueViolation,
            SQLITE_CONSTRAINT_FOREIGNKEY => ErrorKind::ForeignKeyViolation,
            SQLITE_CONSTRAINT_NOTNULL => ErrorKind::NotNullViolation,
            SQLITE_CONSTRAINT_CHECK => ErrorKind::CheckViolation,
            _ => ErrorKind::Other,
        }
    }
}

/// Convert a [`libsql::Error`] into a [`sqlx_core::error::Error`].
///
/// SQLite failures (local or remote) are classified as
/// [`sqlx_core::error::Error::Database`] so that callers can inspect the
/// [`ErrorKind`].  All other errors are mapped to
/// [`sqlx_core::error::Error::Protocol`].
pub fn map_libsql_error(err: libsql::Error) -> sqlx_core::error::Error {
    match &err {
        libsql::Error::SqliteFailure(..) | libsql::Error::RemoteSqliteFailure(..) => {
            sqlx_core::error::Error::Database(Box::new(LibSqlError::from_libsql(err)))
        }
        _ => sqlx_core::error::Error::Protocol(err.to_string()),
    }
}

impl Display for LibSqlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(code) = &self.code {
            write!(f, "[{}] {}", code, self.message)
        } else {
            write!(f, "{}", self.message)
        }
    }
}

impl StdError for LibSqlError {}

impl DatabaseError for LibSqlError {
    fn message(&self) -> &str {
        &self.message
    }

    fn code(&self) -> Option<Cow<'_, str>> {
        self.code.map(|c| Cow::Owned(c.to_string()))
    }

    fn kind(&self) -> ErrorKind {
        if let Some(code) = self.code {
            Self::kind_from_code(code)
        } else {
            ErrorKind::Other
        }
    }

    fn as_error(&self) -> &(dyn StdError + Send + Sync + 'static) {
        self
    }

    fn as_error_mut(&mut self) -> &mut (dyn StdError + Send + Sync + 'static) {
        self
    }

    fn into_error(self: Box<Self>) -> Box<dyn StdError + Send + Sync + 'static> {
        self
    }
}
