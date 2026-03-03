use std::collections::HashMap;
use std::sync::Arc;

use crate::column::LibSqlColumn;
use crate::database::LibSql;
use crate::value::{LibSqlValueData, LibSqlValueRef};

/// A single row from a libSQL query result.
#[derive(Debug)]
pub struct LibSqlRow {
    pub(crate) values: Vec<libsql::Value>,
    pub(crate) columns: Arc<Vec<LibSqlColumn>>,
    pub(crate) column_names: Arc<HashMap<String, usize>>,
}

impl sqlx_core::row::Row for LibSqlRow {
    type Database = LibSql;

    fn columns(&self) -> &[LibSqlColumn] {
        &self.columns
    }

    fn try_get_raw<I>(&self, index: I) -> Result<LibSqlValueRef<'_>, sqlx_core::error::Error>
    where
        I: sqlx_core::column::ColumnIndex<Self>,
    {
        let index = index.index(self)?;
        let value = &self.values[index];
        let type_info = self.columns[index].type_info.clone();

        Ok(LibSqlValueRef {
            inner: LibSqlValueData::Owned(value),
            type_info,
        })
    }
}
