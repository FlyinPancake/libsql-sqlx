use std::fmt::Debug;

use crate::{
    LibSqlArguments, LibSqlColumn, LibSqlConnection, LibSqlQueryResult, LibSqlRow, LibSqlStatement,
    LibSqlTransactionManager, LibSqlTypeInfo, LibSqlValue, LibSqlValueRef,
    arguments::LibSqlArgumentValue,
};

/// Marker type for the libSQL database driver.
///
/// This implements [`sqlx_core::database::Database`] to tie together all the
/// associated types that make up the driver.
#[derive(Debug)]
pub struct LibSql;

impl sqlx_core::database::Database for LibSql {
    type Connection = LibSqlConnection;
    type TransactionManager = LibSqlTransactionManager;
    type Row = LibSqlRow;
    type QueryResult = LibSqlQueryResult;
    type Column = LibSqlColumn;
    type TypeInfo = LibSqlTypeInfo;
    type Value = LibSqlValue;

    type ValueRef<'r> = LibSqlValueRef<'r>;
    type Arguments<'q> = LibSqlArguments<'q>;
    type ArgumentBuffer<'q> = Vec<LibSqlArgumentValue<'q>>;
    type Statement<'q> = LibSqlStatement<'q>;

    const NAME: &'static str = "libSQL";
    const URL_SCHEMES: &'static [&'static str] = &["libsql"];
}

impl sqlx_core::database::HasStatementCache for LibSql {}
