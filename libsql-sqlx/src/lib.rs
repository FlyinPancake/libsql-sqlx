//! SQLx driver for libSQL/Turso databases.
//!
//! This crate provides a full SQLx driver implementation for libSQL,
//! the open-source fork of SQLite by Turso. It supports:
//!
//! - **Local databases**: SQLite-compatible file-based databases
//! - **Remote databases**: HTTP connections to Turso/sqld servers
//! - **Embedded replicas**: Local databases that sync from a remote primary
//!
//! # Connection URLs
//!
//! ```text
//! libsql://:memory:                                          # in-memory
//! libsql:///path/to/file.db                                  # local file
//! libsql://hostname.turso.io?authToken=TOKEN                 # remote
//! libsql://hostname.turso.io?authToken=TOKEN&localReplica=/path  # embedded replica
//! ```

// Re-export everything from the core crate
pub use libsql_sqlx_core::*;

// Type aliases for convenience
pub type LibSqlPool = sqlx_core::pool::Pool<libsql_sqlx_core::LibSql>;
pub type LibSqlPoolOptions = sqlx_core::pool::PoolOptions<libsql_sqlx_core::LibSql>;
pub type LibSqlTransaction<'c> = sqlx_core::transaction::Transaction<'c, libsql_sqlx_core::LibSql>;

/// Convenience trait alias for executors using the libSQL database.
pub trait LibSqlExecutor<'c>:
    sqlx_core::executor::Executor<'c, Database = libsql_sqlx_core::LibSql>
{
}

impl<'c, T> LibSqlExecutor<'c> for T where
    T: sqlx_core::executor::Executor<'c, Database = libsql_sqlx_core::LibSql>
{
}

#[doc(hidden)]
#[cfg(feature = "macros")]
pub use libsql_sqlx_macros as sqlx_macros;

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query {
    ($query:expr) => {{
        $crate::sqlx_macros::expand_query!(source = $query)
    }};
    ($query:expr, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(source = $query, args = [$($args)*])
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_unchecked {
    ($query:expr) => {{
        $crate::sqlx_macros::expand_query!(source = $query, checked = false)
    }};
    ($query:expr, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(source = $query, args = [$($args)*], checked = false)
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_file {
    ($path:literal) => {{
        $crate::sqlx_macros::expand_query!(source_file = $path)
    }};
    ($path:literal, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(source_file = $path, args = [$($args)*])
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_file_unchecked {
    ($path:literal) => {{
        $crate::sqlx_macros::expand_query!(source_file = $path, checked = false)
    }};
    ($path:literal, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(source_file = $path, args = [$($args)*], checked = false)
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_as {
    ($out_struct:path, $query:expr) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source = $query)
    }};
    ($out_struct:path, $query:expr, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source = $query, args = [$($args)*])
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_file_as {
    ($out_struct:path, $path:literal) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source_file = $path)
    }};
    ($out_struct:path, $path:literal, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source_file = $path, args = [$($args)*])
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_as_unchecked {
    ($out_struct:path, $query:expr) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source = $query, checked = false)
    }};
    ($out_struct:path, $query:expr, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source = $query, args = [$($args)*], checked = false)
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_file_as_unchecked {
    ($out_struct:path, $path:literal) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source_file = $path, checked = false)
    }};
    ($out_struct:path, $path:literal, $($args:tt)*) => {{
        $crate::sqlx_macros::expand_query!(record = $out_struct, source_file = $path, args = [$($args)*], checked = false)
    }}
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_scalar {
    ($query:expr) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source = $query)
    };
    ($query:expr, $($args:tt)*) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source = $query, args = [$($args)*])
    }
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_file_scalar {
    ($path:literal) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source_file = $path)
    };
    ($path:literal, $($args:tt)*) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source_file = $path, args = [$($args)*])
    }
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_scalar_unchecked {
    ($query:expr) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source = $query, checked = false)
    };
    ($query:expr, $($args:tt)*) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source = $query, args = [$($args)*], checked = false)
    }
}

#[macro_export]
#[cfg(feature = "macros")]
macro_rules! query_file_scalar_unchecked {
    ($path:literal) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source_file = $path, checked = false)
    };
    ($path:literal, $($args:tt)*) => {
        $crate::sqlx_macros::expand_query!(scalar = _, source_file = $path, args = [$($args)*], checked = false)
    }
}
