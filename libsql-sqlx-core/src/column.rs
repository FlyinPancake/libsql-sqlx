use std::fmt::{self, Debug};

use crate::database::LibSql;
use crate::type_info::LibSqlTypeInfo;

/// Represents a column in a libSQL result set.
#[derive(Clone)]
#[cfg_attr(feature = "offline", derive(serde::Serialize, serde::Deserialize))]
pub struct LibSqlColumn {
    pub(crate) name: String,
    pub(crate) ordinal: usize,
    pub(crate) type_info: LibSqlTypeInfo,
}

impl Debug for LibSqlColumn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LibSqlColumn")
            .field("name", &self.name)
            .field("ordinal", &self.ordinal)
            .field("type_info", &self.type_info)
            .finish()
    }
}

impl sqlx_core::column::Column for LibSqlColumn {
    type Database = LibSql;

    fn ordinal(&self) -> usize {
        self.ordinal
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn type_info(&self) -> &LibSqlTypeInfo {
        &self.type_info
    }
}

// ColumnIndex<LibSqlRow> for &str — look up a column by name
impl sqlx_core::column::ColumnIndex<crate::row::LibSqlRow> for &'_ str {
    fn index(&self, row: &crate::row::LibSqlRow) -> Result<usize, sqlx_core::error::Error> {
        row.column_names
            .get(*self)
            .copied()
            .ok_or_else(|| sqlx_core::error::Error::ColumnNotFound((*self).to_string()))
    }
}

// ColumnIndex<LibSqlStatement> for &str — look up a column by name
impl sqlx_core::column::ColumnIndex<crate::statement::LibSqlStatement<'_>> for &'_ str {
    fn index(
        &self,
        statement: &crate::statement::LibSqlStatement<'_>,
    ) -> Result<usize, sqlx_core::error::Error> {
        statement
            .column_names
            .get(*self)
            .copied()
            .ok_or_else(|| sqlx_core::error::Error::ColumnNotFound((*self).to_string()))
    }
}
