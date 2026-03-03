use std::sync::Arc;

use crate::connection::LibSqlConnection;
use crate::options::LibSqlConnectOptions;

impl LibSqlConnection {
    /// Establish a new connection to a libSQL database.
    pub(crate) async fn establish(
        options: &LibSqlConnectOptions,
    ) -> Result<Self, sqlx_core::error::Error> {
        let db = options.build_database().await?;
        let conn = db.connect().map_err(crate::error::map_libsql_error)?;

        Ok(Self {
            inner: conn,
            db: Arc::new(db),
            options: options.clone(),
            transaction_depth: 0,
        })
    }
}
