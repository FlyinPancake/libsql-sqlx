pub(crate) mod describe;
mod establish;
mod executor;

use std::fmt::{self, Debug};
use std::sync::Arc;

use futures_core::future::BoxFuture;

use crate::database::LibSql;
use crate::options::LibSqlConnectOptions;

/// Result returned by a manual replica sync operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibSqlSyncResult {
    /// Last replicated frame number after sync (if available).
    pub frame_no: Option<u64>,
    /// Number of frames applied during this sync call.
    pub frames_synced: usize,
}

/// A connection to a libSQL database.
///
/// This wraps a [`libsql::Connection`] and the underlying [`libsql::Database`]
/// handle. The `Database` handle is kept alive because it owns the sync state
/// for embedded replicas and manages the connection pool.
pub struct LibSqlConnection {
    /// The underlying libsql connection.
    pub(crate) inner: libsql::Connection,
    /// The database handle (kept alive for lifetime management — embedded
    /// replicas need the Database to outlive all Connections for sync).
    #[allow(dead_code)]
    pub(crate) db: Arc<libsql::Database>,
    /// The options used to create this connection.
    pub(crate) options: LibSqlConnectOptions,
    /// Current transaction nesting depth.
    pub(crate) transaction_depth: usize,
}

impl Debug for LibSqlConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LibSqlConnection")
            .field("options", &self.options)
            .field("transaction_depth", &self.transaction_depth)
            .finish_non_exhaustive()
    }
}

impl sqlx_core::connection::Connection for LibSqlConnection {
    type Database = LibSql;
    type Options = LibSqlConnectOptions;

    fn close(self) -> BoxFuture<'static, Result<(), sqlx_core::error::Error>> {
        // libsql::Connection doesn't have an explicit close method;
        // dropping it is sufficient.
        Box::pin(async move {
            drop(self);
            Ok(())
        })
    }

    fn close_hard(self) -> BoxFuture<'static, Result<(), sqlx_core::error::Error>> {
        self.close()
    }

    fn ping(&mut self) -> BoxFuture<'_, Result<(), sqlx_core::error::Error>> {
        Box::pin(async move {
            // Use query() + next() instead of execute() because execute()
            // returns an error if the statement returns rows.
            let mut rows = self
                .inner
                .query("SELECT 1", ())
                .await
                .map_err(crate::error::map_libsql_error)?;
            // Consume the single row to complete the operation.
            let _ = rows.next().await.map_err(crate::error::map_libsql_error)?;
            Ok(())
        })
    }

    fn begin(
        &mut self,
    ) -> BoxFuture<
        '_,
        Result<sqlx_core::transaction::Transaction<'_, LibSql>, sqlx_core::error::Error>,
    >
    where
        Self: Sized,
    {
        sqlx_core::transaction::Transaction::begin(self, None)
    }

    fn shrink_buffers(&mut self) {
        // No internal buffers to shrink.
    }

    fn flush(&mut self) -> BoxFuture<'_, Result<(), sqlx_core::error::Error>> {
        // libsql handles flushing internally.
        Box::pin(async move { Ok(()) })
    }

    fn should_flush(&self) -> bool {
        false
    }
}

impl LibSqlConnection {
    /// Trigger a manual sync for embedded-replica/offline-sync databases.
    ///
    /// For non-sync connection modes (plain local, in-memory, pure remote),
    /// libsql returns an error which is mapped to `sqlx_core::Error`.
    pub async fn sync(&self) -> Result<LibSqlSyncResult, sqlx_core::error::Error> {
        let replicated = self
            .db
            .sync()
            .await
            .map_err(crate::error::map_libsql_error)?;

        Ok(LibSqlSyncResult {
            frame_no: replicated.frame_no(),
            frames_synced: replicated.frames_synced(),
        })
    }
}
