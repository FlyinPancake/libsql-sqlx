use std::borrow::Cow;

use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};

/// An owned libSQL value.
#[derive(Debug, Clone)]
pub struct LibSqlValue {
    pub(crate) inner: libsql::Value,
    pub(crate) type_info: LibSqlTypeInfo,
}

impl LibSqlValue {
    pub fn new(value: libsql::Value) -> Self {
        let type_info = type_info_from_value(&value);
        Self {
            inner: value,
            type_info,
        }
    }
}

impl sqlx_core::value::Value for LibSqlValue {
    type Database = LibSql;

    fn as_ref(&self) -> LibSqlValueRef<'_> {
        LibSqlValueRef {
            inner: LibSqlValueData::Owned(&self.inner),
            type_info: self.type_info.clone(),
        }
    }

    fn type_info(&self) -> Cow<'_, LibSqlTypeInfo> {
        Cow::Borrowed(&self.type_info)
    }

    fn is_null(&self) -> bool {
        matches!(self.inner, libsql::Value::Null)
    }
}

/// A borrowed reference to a libSQL value.
#[derive(Debug, Clone)]
pub struct LibSqlValueRef<'r> {
    pub(crate) inner: LibSqlValueData<'r>,
    pub(crate) type_info: LibSqlTypeInfo,
}

/// Internal data backing a [`LibSqlValueRef`].
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) enum LibSqlValueData<'r> {
    /// Reference to an owned Value.
    Owned(&'r libsql::Value),
    /// An owned Value (used when we extract from a Row).
    Value(libsql::Value),
}

impl<'r> LibSqlValueRef<'r> {
    pub(crate) fn value(&self) -> &libsql::Value {
        match &self.inner {
            LibSqlValueData::Owned(v) => v,
            LibSqlValueData::Value(v) => v,
        }
    }

    pub fn int(&self) -> Option<i64> {
        match self.value() {
            libsql::Value::Integer(i) => Some(*i),
            _ => None,
        }
    }

    pub fn real(&self) -> Option<f64> {
        match self.value() {
            libsql::Value::Real(f) => Some(*f),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self.value() {
            libsql::Value::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn blob(&self) -> Option<&[u8]> {
        match self.value() {
            libsql::Value::Blob(b) => Some(b.as_slice()),
            _ => None,
        }
    }
}

impl<'r> sqlx_core::value::ValueRef<'r> for LibSqlValueRef<'r> {
    type Database = LibSql;

    fn to_owned(&self) -> LibSqlValue {
        LibSqlValue {
            inner: self.value().clone(),
            type_info: self.type_info.clone(),
        }
    }

    fn type_info(&self) -> Cow<'_, LibSqlTypeInfo> {
        Cow::Borrowed(&self.type_info)
    }

    fn is_null(&self) -> bool {
        matches!(self.value(), libsql::Value::Null)
    }
}

/// Determine the [`LibSqlTypeInfo`] from a runtime [`libsql::Value`].
pub(crate) fn type_info_from_value(value: &libsql::Value) -> LibSqlTypeInfo {
    let data_type = match value {
        libsql::Value::Null => LibSqlDataType::Null,
        libsql::Value::Integer(_) => LibSqlDataType::Integer,
        libsql::Value::Real(_) => LibSqlDataType::Real,
        libsql::Value::Text(_) => LibSqlDataType::Text,
        libsql::Value::Blob(_) => LibSqlDataType::Blob,
    };
    LibSqlTypeInfo::new(data_type)
}
