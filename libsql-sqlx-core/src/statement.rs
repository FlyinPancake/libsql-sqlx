use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use either::Either;

use crate::arguments::LibSqlArguments;
use crate::column::LibSqlColumn;
use crate::database::LibSql;
use crate::type_info::LibSqlTypeInfo;

/// A prepared libSQL statement with metadata.
#[derive(Debug, Clone)]
pub struct LibSqlStatement<'q> {
    pub(crate) sql: Cow<'q, str>,
    pub(crate) parameters: usize,
    pub(crate) columns: Arc<Vec<LibSqlColumn>>,
    pub(crate) column_names: Arc<HashMap<String, usize>>,
}

impl<'q> sqlx_core::statement::Statement<'q> for LibSqlStatement<'q> {
    type Database = LibSql;

    fn to_owned(&self) -> LibSqlStatement<'static> {
        LibSqlStatement {
            sql: Cow::Owned(self.sql.clone().into_owned()),
            parameters: self.parameters,
            columns: Arc::clone(&self.columns),
            column_names: Arc::clone(&self.column_names),
        }
    }

    fn sql(&self) -> &str {
        &self.sql
    }

    fn parameters(&self) -> Option<Either<&[LibSqlTypeInfo], usize>> {
        // libSQL/SQLite doesn't provide typed parameter info,
        // just the count (like SQLite).
        Some(Either::Right(self.parameters))
    }

    fn columns(&self) -> &[LibSqlColumn] {
        &self.columns
    }

    impl_statement_query!(LibSqlArguments<'_>);
}
