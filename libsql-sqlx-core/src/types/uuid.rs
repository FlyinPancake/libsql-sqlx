use std::borrow::Cow;

use sqlx_core::types::uuid::{
    Uuid,
    fmt::{Hyphenated, Simple},
};

use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl sqlx_core::types::Type<LibSql> for Uuid {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Blob)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(
            ty.data_type(),
            LibSqlDataType::Blob | LibSqlDataType::Text | LibSqlDataType::Null
        )
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for Uuid {
    fn encode_by_ref(
        &self,
        args: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        args.push(LibSqlArgumentValue::Blob(Cow::Owned(
            self.as_bytes().to_vec(),
        )));

        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl sqlx_core::decode::Decode<'_, LibSql> for Uuid {
    fn decode(value: LibSqlValueRef<'_>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Blob(bytes) => Uuid::from_slice(bytes).map_err(Into::into),
            libsql::Value::Text(text) => Uuid::parse_str(text).map_err(Into::into),
            _ => Err("invalid UUID representation".into()),
        }
    }
}

impl sqlx_core::types::Type<LibSql> for Hyphenated {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Text)
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for Hyphenated {
    fn encode_by_ref(
        &self,
        args: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        args.push(LibSqlArgumentValue::Text(Cow::Owned(self.to_string())));

        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl sqlx_core::decode::Decode<'_, LibSql> for Hyphenated {
    fn decode(value: LibSqlValueRef<'_>) -> Result<Self, sqlx_core::error::BoxDynError> {
        let uuid: Result<Uuid, sqlx_core::error::BoxDynError> = match value.value() {
            libsql::Value::Text(text) => Uuid::parse_str(text).map_err(Into::into),
            libsql::Value::Blob(bytes) => Uuid::from_slice(bytes).map_err(Into::into),
            _ => Err("invalid UUID representation".into()),
        };

        Ok(uuid?.hyphenated())
    }
}

impl sqlx_core::types::Type<LibSql> for Simple {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Text)
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for Simple {
    fn encode_by_ref(
        &self,
        args: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        args.push(LibSqlArgumentValue::Text(Cow::Owned(self.to_string())));

        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl sqlx_core::decode::Decode<'_, LibSql> for Simple {
    fn decode(value: LibSqlValueRef<'_>) -> Result<Self, sqlx_core::error::BoxDynError> {
        let uuid: Result<Uuid, sqlx_core::error::BoxDynError> = match value.value() {
            libsql::Value::Text(text) => Uuid::parse_str(text).map_err(Into::into),
            libsql::Value::Blob(bytes) => Uuid::from_slice(bytes).map_err(Into::into),
            _ => Err("invalid UUID representation".into()),
        };

        Ok(uuid?.simple())
    }
}
