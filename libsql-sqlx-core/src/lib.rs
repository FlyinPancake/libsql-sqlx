#[macro_use]
extern crate sqlx_core;

mod arguments;
mod column;
mod connection;
mod database;
mod error;
mod options;
mod query_result;
mod row;
mod statement;
mod transaction;
mod type_checking;
mod type_info;
mod types;
mod value;

#[cfg(feature = "macros")]
mod macros;

#[cfg(feature = "migrate")]
mod migrate;

#[cfg(feature = "any")]
pub mod any;

pub use arguments::{LibSqlArgumentValue, LibSqlArguments};
pub use column::LibSqlColumn;
pub use connection::{LibSqlConnection, LibSqlSyncResult};
pub use database::LibSql;
pub use error::{LibSqlError, map_libsql_error};
pub use options::LibSqlConnectOptions;
pub use query_result::LibSqlQueryResult;
pub use row::LibSqlRow;
pub use statement::LibSqlStatement;
pub use transaction::LibSqlTransactionManager;
pub use type_info::{LibSqlDataType, LibSqlTypeInfo};
pub use value::{LibSqlValue, LibSqlValueRef};

// Macro invocations for boilerplate trait implementations.
// Must live here (in the crate that defines the types) to satisfy orphan rules.
impl_into_arguments_for_arguments!(LibSqlArguments<'q>);
impl_column_index_for_row!(LibSqlRow);
impl_column_index_for_statement!(LibSqlStatement);
impl_acquire!(LibSql, LibSqlConnection);
impl_encode_for_option!(LibSql);

/// Blocking describe function for compile-time query checking macros.
///
/// This connects to the database synchronously and describes the query,
/// returning column and parameter metadata.
pub fn describe_blocking(
    query: &str,
    database_url: &str,
) -> Result<sqlx_core::describe::Describe<LibSql>, sqlx_core::error::Error> {
    use tokio::runtime::Runtime;

    let rt = Runtime::new().map_err(sqlx_core::error::Error::Io)?;
    rt.block_on(async {
        let opts: LibSqlConnectOptions = database_url.parse()?;
        let db = opts.build_database().await?;
        let conn = db.connect().map_err(crate::error::map_libsql_error)?;
        connection::describe::describe(&conn, query).await
    })
}
