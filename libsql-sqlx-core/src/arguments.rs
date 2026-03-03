use std::borrow::Cow;

use crate::database::LibSql;

/// A single argument value for a libSQL query.
#[derive(Debug, Clone)]
pub enum LibSqlArgumentValue<'q> {
    Null,
    Integer(i64),
    Real(f64),
    Text(Cow<'q, str>),
    Blob(Cow<'q, [u8]>),
}

impl<'q> LibSqlArgumentValue<'q> {
    /// Convert this argument value into a [`libsql::Value`] suitable for binding.
    pub fn to_libsql_value(&self) -> libsql::Value {
        match self {
            LibSqlArgumentValue::Null => libsql::Value::Null,
            LibSqlArgumentValue::Integer(i) => libsql::Value::Integer(*i),
            LibSqlArgumentValue::Real(f) => libsql::Value::Real(*f),
            LibSqlArgumentValue::Text(s) => libsql::Value::Text(s.to_string()),
            LibSqlArgumentValue::Blob(b) => libsql::Value::Blob(b.to_vec()),
        }
    }

    /// Convert borrowed references to owned, making the value `'static`.
    pub fn into_static(self) -> LibSqlArgumentValue<'static> {
        match self {
            LibSqlArgumentValue::Null => LibSqlArgumentValue::Null,
            LibSqlArgumentValue::Integer(i) => LibSqlArgumentValue::Integer(i),
            LibSqlArgumentValue::Real(f) => LibSqlArgumentValue::Real(f),
            LibSqlArgumentValue::Text(s) => LibSqlArgumentValue::Text(Cow::Owned(s.into_owned())),
            LibSqlArgumentValue::Blob(b) => LibSqlArgumentValue::Blob(Cow::Owned(b.into_owned())),
        }
    }
}

/// A collection of arguments for a libSQL query.
#[derive(Debug, Default)]
pub struct LibSqlArguments<'q> {
    pub(crate) values: Vec<LibSqlArgumentValue<'q>>,
}

impl<'q> LibSqlArguments<'q> {
    /// Convert all argument values to a [`Vec<libsql::Value>`] for passing to the libsql API.
    pub fn into_libsql_values(&self) -> Vec<libsql::Value> {
        self.values.iter().map(|v| v.to_libsql_value()).collect()
    }
}

impl<'q> sqlx_core::arguments::Arguments<'q> for LibSqlArguments<'q> {
    type Database = LibSql;

    fn reserve(&mut self, additional: usize, _size: usize) {
        self.values.reserve(additional);
    }

    fn add<T>(&mut self, value: T) -> Result<(), sqlx_core::error::BoxDynError>
    where
        T: 'q + sqlx_core::encode::Encode<'q, LibSql> + sqlx_core::types::Type<LibSql>,
    {
        let _ = value.encode(&mut self.values)?;
        Ok(())
    }

    fn len(&self) -> usize {
        self.values.len()
    }

    fn format_placeholder<W: std::fmt::Write>(&self, writer: &mut W) -> std::fmt::Result {
        writer.write_str("?")
    }
}
