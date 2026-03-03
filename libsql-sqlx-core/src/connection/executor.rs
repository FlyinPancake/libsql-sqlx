use std::collections::HashMap;
use std::sync::Arc;

use either::Either;
use futures_core::future::BoxFuture;
use futures_core::stream::BoxStream;

use crate::column::LibSqlColumn;
use crate::connection::LibSqlConnection;
use crate::database::LibSql;
use crate::error::map_libsql_error;
use crate::query_result::LibSqlQueryResult;
use crate::row::LibSqlRow;
use crate::statement::LibSqlStatement;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};

/// Build column metadata from a [`libsql::Rows`] handle.
fn build_columns_from_rows(
    rows: &libsql::Rows,
) -> (Arc<Vec<LibSqlColumn>>, Arc<HashMap<String, usize>>) {
    let num_columns = rows.column_count() as usize;
    let mut columns = Vec::with_capacity(num_columns);
    let mut column_names = HashMap::with_capacity(num_columns);

    for i in 0..num_columns {
        let idx = i as i32;
        let name = rows
            .column_name(idx)
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("column{}", i));

        let type_info = match rows.column_type(idx) {
            Ok(vt) => match vt {
                libsql::ValueType::Integer => LibSqlTypeInfo::new(LibSqlDataType::Integer),
                libsql::ValueType::Real => LibSqlTypeInfo::new(LibSqlDataType::Real),
                libsql::ValueType::Text => LibSqlTypeInfo::new(LibSqlDataType::Text),
                libsql::ValueType::Blob => LibSqlTypeInfo::new(LibSqlDataType::Blob),
                libsql::ValueType::Null => LibSqlTypeInfo::new(LibSqlDataType::Null),
            },
            Err(_) => LibSqlTypeInfo::new(LibSqlDataType::Null),
        };

        column_names.insert(name.clone(), i);
        columns.push(LibSqlColumn {
            name,
            ordinal: i,
            type_info,
        });
    }

    (Arc::new(columns), Arc::new(column_names))
}

/// Extract all values from a [`libsql::Row`] into a [`Vec<libsql::Value>`].
fn extract_row_values(
    row: &libsql::Row,
    num_columns: usize,
) -> Result<Vec<libsql::Value>, sqlx_core::error::Error> {
    let mut values = Vec::with_capacity(num_columns);
    for i in 0..num_columns {
        let value = row
            .get_value(i as i32)
            .map_err(|e| sqlx_core::error::Error::Protocol(e.to_string()))?;
        values.push(value);
    }
    Ok(values)
}

impl<'c> sqlx_core::executor::Executor<'c> for &'c mut LibSqlConnection {
    type Database = LibSql;

    fn fetch_many<'e, 'q: 'e, E>(
        self,
        query: E,
    ) -> BoxStream<'e, Result<Either<LibSqlQueryResult, LibSqlRow>, sqlx_core::error::Error>>
    where
        'c: 'e,
        E: 'q + sqlx_core::executor::Execute<'q, LibSql>,
    {
        let sql = query.sql().to_string();
        let mut query = query;
        let arguments = match query.take_arguments() {
            Ok(args) => args,
            Err(e) => {
                return Box::pin(futures_util::stream::once(async move {
                    Err(sqlx_core::error::Error::Encode(e))
                }));
            }
        };

        Box::pin(async_stream::try_stream! {
            let params = match &arguments {
                Some(args) => args.into_libsql_values(),
                None => vec![],
            };

            let mut rows = self.inner.query(&sql, libsql::params::Params::Positional(params))
                .await
                .map_err(map_libsql_error)?;

            let (columns, column_names) = build_columns_from_rows(&rows);
            let num_columns = columns.len();

            while let Some(row) = rows.next().await
                .map_err(map_libsql_error)?
            {
                let values = extract_row_values(&row, num_columns)?;

                let sqlx_row = LibSqlRow {
                    values,
                    columns: Arc::clone(&columns),
                    column_names: Arc::clone(&column_names),
                };

                yield Either::Right(sqlx_row);
            }

            // After iterating all rows, yield a query result
            let changes = self.inner.changes();
            let last_insert_rowid = self.inner.last_insert_rowid();
            yield Either::Left(LibSqlQueryResult {
                changes,
                last_insert_rowid,
            });
        })
    }

    fn fetch_optional<'e, 'q: 'e, E>(
        self,
        query: E,
    ) -> BoxFuture<'e, Result<Option<LibSqlRow>, sqlx_core::error::Error>>
    where
        'c: 'e,
        E: 'q + sqlx_core::executor::Execute<'q, LibSql>,
    {
        let sql = query.sql().to_string();
        let mut query = query;
        let arguments = match query.take_arguments() {
            Ok(args) => args,
            Err(e) => {
                return Box::pin(async move { Err(sqlx_core::error::Error::Encode(e)) });
            }
        };

        Box::pin(async move {
            let params = match &arguments {
                Some(args) => args.into_libsql_values(),
                None => vec![],
            };

            let mut rows = self
                .inner
                .query(&sql, libsql::params::Params::Positional(params))
                .await
                .map_err(map_libsql_error)?;

            let (columns, column_names) = build_columns_from_rows(&rows);
            let num_columns = columns.len();

            match rows.next().await.map_err(map_libsql_error)? {
                Some(row) => {
                    let values = extract_row_values(&row, num_columns)?;
                    Ok(Some(LibSqlRow {
                        values,
                        columns,
                        column_names,
                    }))
                }
                None => Ok(None),
            }
        })
    }

    fn prepare_with<'e, 'q: 'e>(
        self,
        sql: &'q str,
        _parameters: &'e [LibSqlTypeInfo],
    ) -> BoxFuture<'e, Result<LibSqlStatement<'q>, sqlx_core::error::Error>>
    where
        'c: 'e,
    {
        Box::pin(async move {
            // Use describe to get column info
            let describe = crate::connection::describe::describe(&self.inner, sql).await?;

            let columns: Vec<_> = describe.columns;
            let column_names: HashMap<String, usize> = columns
                .iter()
                .enumerate()
                .map(|(i, col)| (col.name.clone(), i))
                .collect();

            let parameters = match describe.parameters {
                Some(either::Either::Right(n)) => n,
                Some(either::Either::Left(ref v)) => v.len(),
                None => 0,
            };

            Ok(LibSqlStatement {
                sql: std::borrow::Cow::Borrowed(sql),
                parameters,
                columns: Arc::new(columns),
                column_names: Arc::new(column_names),
            })
        })
    }

    fn describe<'e, 'q: 'e>(
        self,
        sql: &'q str,
    ) -> BoxFuture<'e, Result<sqlx_core::describe::Describe<LibSql>, sqlx_core::error::Error>>
    where
        'c: 'e,
    {
        Box::pin(async move { crate::connection::describe::describe(&self.inner, sql).await })
    }
}
