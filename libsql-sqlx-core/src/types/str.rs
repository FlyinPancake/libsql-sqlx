use std::borrow::Cow;

use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl sqlx_core::types::Type<LibSql> for str {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Text)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(
            ty.data_type(),
            LibSqlDataType::Text
                | LibSqlDataType::Date
                | LibSqlDataType::Time
                | LibSqlDataType::Datetime
                | LibSqlDataType::Null
        )
    }
}

impl sqlx_core::types::Type<LibSql> for String {
    fn type_info() -> LibSqlTypeInfo {
        <str as sqlx_core::types::Type<LibSql>>::type_info()
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        <str as sqlx_core::types::Type<LibSql>>::compatible(ty)
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for &'q str {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Text(Cow::Borrowed(self)));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for String {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Text(Cow::Owned(self.clone())));
        Ok(sqlx_core::encode::IsNull::No)
    }

    fn encode(
        self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Text(Cow::Owned(self)));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for String {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Text(s) => Ok(s.clone()),
            libsql::Value::Integer(i) => Ok(i.to_string()),
            libsql::Value::Real(f) => Ok(f.to_string()),
            libsql::Value::Blob(b) => String::from_utf8(b.clone())
                .map_err(|e| Box::new(e) as sqlx_core::error::BoxDynError),
            libsql::Value::Null => Err("cannot decode String from NULL".into()),
        }
    }
}

impl<'q> sqlx_core::types::Type<LibSql> for Cow<'q, str> {
    fn type_info() -> LibSqlTypeInfo {
        <str as sqlx_core::types::Type<LibSql>>::type_info()
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        <str as sqlx_core::types::Type<LibSql>>::compatible(ty)
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for Cow<'q, str> {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Text(Cow::Owned(self.to_string())));
        Ok(sqlx_core::encode::IsNull::No)
    }
}
