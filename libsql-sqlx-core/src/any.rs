use std::borrow::Cow;

use either::Either;
use futures_core::future::BoxFuture;
use futures_core::stream::BoxStream;
use futures_util::StreamExt;

use sqlx_core::any::{
    Any, AnyArguments, AnyColumn, AnyConnectOptions, AnyConnectionBackend, AnyQueryResult, AnyRow,
    AnyStatement, AnyTypeInfo, AnyTypeInfoKind, AnyValueKind,
};
use sqlx_core::connection::Connection;
use sqlx_core::database::Database;
use sqlx_core::describe::Describe;
use sqlx_core::executor::Executor;
use sqlx_core::ext::ustr::UStr;
use sqlx_core::transaction::TransactionManager;

use crate::arguments::{LibSqlArgumentValue, LibSqlArguments};
use crate::database::LibSql;
use crate::options::LibSqlConnectOptions;
use crate::query_result::LibSqlQueryResult;
use crate::type_info::LibSqlDataType;
use crate::{LibSqlColumn, LibSqlConnection, LibSqlRow, LibSqlTransactionManager, LibSqlTypeInfo};

sqlx_core::declare_driver_with_optional_migrate!(DRIVER = LibSql);

impl AnyConnectionBackend for LibSqlConnection {
    fn name(&self) -> &str {
        <LibSql as Database>::NAME
    }

    fn close(self: Box<Self>) -> BoxFuture<'static, sqlx_core::Result<()>> {
        Connection::close(*self)
    }

    fn close_hard(self: Box<Self>) -> BoxFuture<'static, sqlx_core::Result<()>> {
        Connection::close_hard(*self)
    }

    fn ping(&mut self) -> BoxFuture<'_, sqlx_core::Result<()>> {
        Connection::ping(self)
    }

    fn begin(
        &mut self,
        statement: Option<Cow<'static, str>>,
    ) -> BoxFuture<'_, sqlx_core::Result<()>> {
        LibSqlTransactionManager::begin(self, statement)
    }

    fn commit(&mut self) -> BoxFuture<'_, sqlx_core::Result<()>> {
        LibSqlTransactionManager::commit(self)
    }

    fn rollback(&mut self) -> BoxFuture<'_, sqlx_core::Result<()>> {
        LibSqlTransactionManager::rollback(self)
    }

    fn start_rollback(&mut self) {
        LibSqlTransactionManager::start_rollback(self)
    }

    fn get_transaction_depth(&self) -> usize {
        LibSqlTransactionManager::get_transaction_depth(self)
    }

    fn shrink_buffers(&mut self) {
        Connection::shrink_buffers(self)
    }

    fn flush(&mut self) -> BoxFuture<'_, sqlx_core::Result<()>> {
        Connection::flush(self)
    }

    fn should_flush(&self) -> bool {
        Connection::should_flush(self)
    }

    #[cfg(feature = "migrate")]
    fn as_migrate(
        &mut self,
    ) -> sqlx_core::Result<&mut (dyn sqlx_core::migrate::Migrate + Send + 'static)> {
        Ok(self)
    }

    fn fetch_many<'q>(
        &'q mut self,
        query: &'q str,
        _persistent: bool,
        arguments: Option<AnyArguments<'q>>,
    ) -> BoxStream<'q, sqlx_core::Result<Either<AnyQueryResult, AnyRow>>> {
        let args = arguments.map(map_arguments);

        let stream = match args {
            Some(Ok(args)) => {
                Executor::fetch_many(self, sqlx_core::query::query_with::<LibSql, _>(query, args))
                    .left_stream()
            }
            Some(Err(e)) => {
                return Box::pin(futures_util::stream::once(async move { Err(e) }));
            }
            None => {
                Executor::fetch_many(self, sqlx_core::query::query::<LibSql>(query)).right_stream()
            }
        };

        Box::pin(stream.map(move |res| match res? {
            Either::Left(result) => Ok(Either::Left(map_result(result))),
            Either::Right(row) => Ok(Either::Right(AnyRow::try_from(&row)?)),
        }))
    }

    fn fetch_optional<'q>(
        &'q mut self,
        query: &'q str,
        _persistent: bool,
        arguments: Option<AnyArguments<'q>>,
    ) -> BoxFuture<'q, sqlx_core::Result<Option<AnyRow>>> {
        let args = arguments.map(map_arguments).transpose();

        Box::pin(async move {
            let row = match args? {
                Some(args) => {
                    Executor::fetch_optional(
                        self,
                        sqlx_core::query::query_with::<LibSql, _>(query, args),
                    )
                    .await?
                }
                None => {
                    Executor::fetch_optional(self, sqlx_core::query::query::<LibSql>(query)).await?
                }
            };

            row.map(|r| AnyRow::try_from(&r)).transpose()
        })
    }

    fn prepare_with<'c, 'q: 'c>(
        &'c mut self,
        sql: &'q str,
        _parameters: &[AnyTypeInfo],
    ) -> BoxFuture<'c, sqlx_core::Result<AnyStatement<'q>>> {
        Box::pin(async move {
            let statement = Executor::prepare_with(self, sql, &[]).await?;
            AnyStatement::try_from_statement(
                sql,
                &statement,
                map_column_names_arc(&statement.column_names),
            )
        })
    }

    fn describe<'q>(&'q mut self, sql: &'q str) -> BoxFuture<'q, sqlx_core::Result<Describe<Any>>> {
        Box::pin(async move { Executor::describe(self, sql).await?.try_into_any() })
    }
}

impl TryFrom<&LibSqlTypeInfo> for AnyTypeInfo {
    type Error = sqlx_core::Error;

    fn try_from(ty: &LibSqlTypeInfo) -> Result<Self, Self::Error> {
        Ok(AnyTypeInfo {
            kind: match ty.data_type() {
                LibSqlDataType::Null => AnyTypeInfoKind::Null,
                LibSqlDataType::Bool => AnyTypeInfoKind::Bool,
                LibSqlDataType::Int4 => AnyTypeInfoKind::Integer,
                LibSqlDataType::Integer => AnyTypeInfoKind::BigInt,
                LibSqlDataType::Real => AnyTypeInfoKind::Double,
                LibSqlDataType::Text
                | LibSqlDataType::Date
                | LibSqlDataType::Time
                | LibSqlDataType::Datetime => AnyTypeInfoKind::Text,
                LibSqlDataType::Blob => AnyTypeInfoKind::Blob,
            },
        })
    }
}

impl TryFrom<&LibSqlColumn> for AnyColumn {
    type Error = sqlx_core::Error;

    fn try_from(col: &LibSqlColumn) -> Result<Self, Self::Error> {
        let type_info =
            AnyTypeInfo::try_from(&col.type_info).map_err(|e| sqlx_core::Error::ColumnDecode {
                index: col.name.to_string(),
                source: e.into(),
            })?;

        Ok(AnyColumn {
            ordinal: col.ordinal,
            name: col.name.clone().into(),
            type_info,
        })
    }
}

impl TryFrom<&LibSqlRow> for AnyRow {
    type Error = sqlx_core::Error;

    fn try_from(row: &LibSqlRow) -> Result<Self, Self::Error> {
        AnyRow::map_from(row, map_column_names_arc(&row.column_names))
    }
}

impl TryFrom<&AnyConnectOptions> for LibSqlConnectOptions {
    type Error = sqlx_core::Error;

    fn try_from(opts: &AnyConnectOptions) -> Result<Self, Self::Error> {
        let mut out = LibSqlConnectOptions::from_url(&opts.database_url)?;
        out.log_settings = opts.log_settings.clone();
        Ok(out)
    }
}

fn map_arguments(args: AnyArguments<'_>) -> Result<LibSqlArguments<'_>, sqlx_core::Error> {
    let values = args
        .values
        .0
        .into_iter()
        .map(|val| -> Result<LibSqlArgumentValue<'_>, sqlx_core::Error> {
            match val {
                AnyValueKind::Null(_) => Ok(LibSqlArgumentValue::Null),
                AnyValueKind::Bool(b) => Ok(LibSqlArgumentValue::Integer(if b { 1 } else { 0 })),
                AnyValueKind::SmallInt(i) => Ok(LibSqlArgumentValue::Integer(i as i64)),
                AnyValueKind::Integer(i) => Ok(LibSqlArgumentValue::Integer(i as i64)),
                AnyValueKind::BigInt(i) => Ok(LibSqlArgumentValue::Integer(i)),
                AnyValueKind::Real(r) => Ok(LibSqlArgumentValue::Real(r as f64)),
                AnyValueKind::Double(d) => Ok(LibSqlArgumentValue::Real(d)),
                AnyValueKind::Text(t) => Ok(LibSqlArgumentValue::Text(t)),
                AnyValueKind::Blob(b) => Ok(LibSqlArgumentValue::Blob(b)),
                _ => Err(sqlx_core::Error::AnyDriverError(
                    format!("unsupported Any argument kind for libSQL: {val:?}").into(),
                )),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(LibSqlArguments { values })
}

fn map_column_names_arc(
    names: &std::sync::Arc<std::collections::HashMap<String, usize>>,
) -> std::sync::Arc<sqlx_core::HashMap<UStr, usize>> {
    let mapped = names
        .iter()
        .map(|(k, v)| (UStr::from(k.clone()), *v))
        .collect();
    std::sync::Arc::new(mapped)
}

fn map_result(res: LibSqlQueryResult) -> AnyQueryResult {
    AnyQueryResult {
        rows_affected: res.rows_affected(),
        last_insert_id: Some(res.last_insert_rowid()),
    }
}
