use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl<T> sqlx_core::types::Type<LibSql> for sqlx_core::types::Json<T> {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Text)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        <&str as sqlx_core::types::Type<LibSql>>::compatible(ty)
    }
}

impl<T> sqlx_core::encode::Encode<'_, LibSql> for sqlx_core::types::Json<T>
where
    T: Serialize,
{
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        <String as sqlx_core::encode::Encode<LibSql>>::encode(self.encode_to_string()?, buf)
    }
}

impl<'r, T> sqlx_core::decode::Decode<'r, LibSql> for sqlx_core::types::Json<T>
where
    T: DeserializeOwned,
{
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Text(text) => Ok(sqlx_core::types::Json(serde_json::from_str(text)?)),
            libsql::Value::Blob(bytes) => {
                Ok(sqlx_core::types::Json(serde_json::from_slice(bytes)?))
            }
            other => Err(format!("cannot decode JSON from {:?}", other).into()),
        }
    }
}
