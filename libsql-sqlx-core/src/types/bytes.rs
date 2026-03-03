use std::borrow::Cow;

use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl sqlx_core::types::Type<LibSql> for [u8] {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Blob)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(ty.data_type(), LibSqlDataType::Blob | LibSqlDataType::Null)
    }
}

impl sqlx_core::types::Type<LibSql> for Vec<u8> {
    fn type_info() -> LibSqlTypeInfo {
        <[u8] as sqlx_core::types::Type<LibSql>>::type_info()
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        <[u8] as sqlx_core::types::Type<LibSql>>::compatible(ty)
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for &'q [u8] {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Blob(Cow::Borrowed(self)));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for Vec<u8> {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Blob(Cow::Owned(self.clone())));
        Ok(sqlx_core::encode::IsNull::No)
    }

    fn encode(
        self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Blob(Cow::Owned(self)));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for Vec<u8> {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Blob(b) => Ok(b.clone()),
            libsql::Value::Text(s) => Ok(s.as_bytes().to_vec()),
            other => Err(format!("cannot decode Vec<u8> from {:?}", other).into()),
        }
    }
}
