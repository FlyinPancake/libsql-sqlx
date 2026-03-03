use std::borrow::Cow;

use futures_core::future::BoxFuture;

use crate::connection::LibSqlConnection;
use crate::database::LibSql;

/// Manages transaction state for a libSQL connection.
pub struct LibSqlTransactionManager;

impl sqlx_core::transaction::TransactionManager for LibSqlTransactionManager {
    type Database = LibSql;

    fn begin<'conn>(
        conn: &'conn mut LibSqlConnection,
        statement: Option<Cow<'static, str>>,
    ) -> BoxFuture<'conn, Result<(), sqlx_core::error::Error>> {
        Box::pin(async move {
            let depth = conn.transaction_depth;
            let sql = if depth == 0 {
                statement.unwrap_or(Cow::Borrowed("BEGIN"))
            } else {
                Cow::Owned(format!("SAVEPOINT _sqlx_savepoint_{}", depth))
            };

            conn.inner
                .execute(sql.as_ref(), ())
                .await
                .map_err(crate::error::map_libsql_error)?;

            conn.transaction_depth += 1;
            Ok(())
        })
    }

    fn commit(conn: &mut LibSqlConnection) -> BoxFuture<'_, Result<(), sqlx_core::error::Error>> {
        Box::pin(async move {
            if conn.transaction_depth == 0 {
                return Ok(());
            }

            conn.transaction_depth -= 1;
            let sql = if conn.transaction_depth == 0 {
                Cow::Borrowed("COMMIT")
            } else {
                Cow::Owned(format!(
                    "RELEASE SAVEPOINT _sqlx_savepoint_{}",
                    conn.transaction_depth
                ))
            };

            conn.inner
                .execute(sql.as_ref(), ())
                .await
                .map_err(crate::error::map_libsql_error)?;

            Ok(())
        })
    }

    fn rollback(conn: &mut LibSqlConnection) -> BoxFuture<'_, Result<(), sqlx_core::error::Error>> {
        Box::pin(async move {
            if conn.transaction_depth == 0 {
                return Ok(());
            }

            conn.transaction_depth -= 1;
            let sql = if conn.transaction_depth == 0 {
                Cow::Borrowed("ROLLBACK")
            } else {
                Cow::Owned(format!(
                    "ROLLBACK TO SAVEPOINT _sqlx_savepoint_{}",
                    conn.transaction_depth
                ))
            };

            conn.inner
                .execute(sql.as_ref(), ())
                .await
                .map_err(crate::error::map_libsql_error)?;

            Ok(())
        })
    }

    fn start_rollback(conn: &mut LibSqlConnection) {
        // This is a synchronous hint that we should rollback.
        // We'll just mark the depth so subsequent operations know we're rolling back.
        // The actual rollback SQL is executed in `rollback()`.
        if conn.transaction_depth > 0 {
            conn.transaction_depth -= 1;
        }
    }

    fn get_transaction_depth(conn: &LibSqlConnection) -> usize {
        conn.transaction_depth
    }
}
