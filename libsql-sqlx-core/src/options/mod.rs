mod connect;
mod parse;

use std::time::Duration;

use sqlx_core::connection::LogSettings;

/// Connection options for a libSQL database.
///
/// Supports multiple connection modes through URL scheme parsing:
///
/// - **Local file**: `libsql:///path/to/file.db` or `libsql://file.db`
/// - **In-memory**: `libsql://:memory:`
/// - **Remote (Turso)**: `libsql://hostname.turso.io?authToken=TOKEN`
/// - **Embedded replica**: `libsql://hostname.turso.io?authToken=TOKEN&localReplica=/path/to/local.db`
#[derive(Debug, Clone)]
pub struct LibSqlConnectOptions {
    /// The connection mode.
    pub(crate) mode: LibSqlConnectionMode,
    /// Logging settings for executed statements.
    pub(crate) log_settings: LogSettings,
    /// Statement cache capacity. Default: 100.
    pub(crate) statement_cache_capacity: usize,
}

/// How to connect to the libSQL database.
#[derive(Debug, Clone)]
pub enum LibSqlConnectionMode {
    /// Local database file.
    Local { path: String },
    /// In-memory database.
    Memory,
    /// Remote database via HTTP (Turso/sqld).
    Remote { url: String, auth_token: String },
    /// Embedded replica: local file syncing from a remote primary.
    Replica {
        url: String,
        auth_token: String,
        local_path: String,
        sync_interval: Option<Duration>,
    },
}

impl LibSqlConnectOptions {
    /// Create options for a local database file.
    pub fn new_local(path: impl Into<String>) -> Self {
        Self {
            mode: LibSqlConnectionMode::Local { path: path.into() },
            log_settings: LogSettings::default(),
            statement_cache_capacity: 100,
        }
    }

    /// Create options for an in-memory database.
    pub fn new_memory() -> Self {
        Self {
            mode: LibSqlConnectionMode::Memory,
            log_settings: LogSettings::default(),
            statement_cache_capacity: 100,
        }
    }

    /// Create options for a remote Turso/sqld database.
    pub fn new_remote(url: impl Into<String>, auth_token: impl Into<String>) -> Self {
        Self {
            mode: LibSqlConnectionMode::Remote {
                url: url.into(),
                auth_token: auth_token.into(),
            },
            log_settings: LogSettings::default(),
            statement_cache_capacity: 100,
        }
    }

    /// Create options for an embedded replica.
    pub fn new_replica(
        url: impl Into<String>,
        auth_token: impl Into<String>,
        local_path: impl Into<String>,
    ) -> Self {
        Self {
            mode: LibSqlConnectionMode::Replica {
                url: url.into(),
                auth_token: auth_token.into(),
                local_path: local_path.into(),
                sync_interval: None,
            },
            log_settings: LogSettings::default(),
            statement_cache_capacity: 100,
        }
    }

    /// Set the statement cache capacity.
    pub fn statement_cache_capacity(mut self, capacity: usize) -> Self {
        self.statement_cache_capacity = capacity;
        self
    }

    /// Build a [`libsql::Database`] from these options.
    pub(crate) async fn build_database(&self) -> Result<libsql::Database, sqlx_core::error::Error> {
        let db = match &self.mode {
            LibSqlConnectionMode::Local { path } => libsql::Builder::new_local(path)
                .build()
                .await
                .map_err(crate::error::map_libsql_error)?,

            LibSqlConnectionMode::Memory => libsql::Builder::new_local(":memory:")
                .build()
                .await
                .map_err(crate::error::map_libsql_error)?,

            LibSqlConnectionMode::Remote { url, auth_token } => {
                libsql::Builder::new_remote(url.clone(), auth_token.clone())
                    .build()
                    .await
                    .map_err(crate::error::map_libsql_error)?
            }

            LibSqlConnectionMode::Replica {
                url,
                auth_token,
                local_path,
                sync_interval,
            } => {
                let mut builder = libsql::Builder::new_remote_replica(
                    local_path,
                    url.clone(),
                    auth_token.clone(),
                );
                if let Some(interval) = sync_interval {
                    builder = builder.sync_interval(*interval);
                }
                builder
                    .build()
                    .await
                    .map_err(crate::error::map_libsql_error)?
            }
        };
        Ok(db)
    }
}

impl Default for LibSqlConnectOptions {
    fn default() -> Self {
        Self::new_memory()
    }
}
