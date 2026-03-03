use either::Either;

use crate::column::LibSqlColumn;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};

/// Describe a SQL query against a libSQL connection.
///
/// Returns column metadata and parameter information without executing the query.
pub(crate) async fn describe(
    conn: &libsql::Connection,
    sql: &str,
) -> Result<sqlx_core::describe::Describe<LibSql>, sqlx_core::error::Error> {
    // Prepare the statement to get metadata
    let stmt = conn
        .prepare(sql)
        .await
        .map_err(crate::error::map_libsql_error)?;

    // Get column info via Statement::columns()
    let libsql_columns = stmt.columns();
    let num_columns = libsql_columns.len();

    let mut columns = Vec::with_capacity(num_columns);
    let mut nullable = Vec::with_capacity(num_columns);

    for (i, col) in libsql_columns.iter().enumerate() {
        let name = col.name().to_string();

        // Use declared type from the column if available
        let type_info = match col.decl_type() {
            Some(decltype) => LibSqlTypeInfo::from_declared_type(decltype),
            None => {
                // No declared type available; default to Null (will be refined at runtime)
                LibSqlTypeInfo::new(LibSqlDataType::Null)
            }
        };

        columns.push(LibSqlColumn {
            name,
            ordinal: i,
            type_info,
        });

        // Nullability: we don't have enough information from the prepared
        // statement alone, so we report None (unknown).
        nullable.push(None);
    }

    // Parameter count
    let param_count = stmt.parameter_count();

    Ok(sqlx_core::describe::Describe {
        columns,
        parameters: Some(Either::Right(param_count)),
        nullable,
    })
}
