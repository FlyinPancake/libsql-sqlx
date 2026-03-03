use std::fmt::Display;
use std::str::FromStr;

use sqlx_core::types::Text;

use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl<T> sqlx_core::types::Type<LibSql> for Text<T> {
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

impl<'q, T: Display> sqlx_core::encode::Encode<'q, LibSql> for Text<T> {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Text(self.0.to_string().into()));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'r, T: FromStr> sqlx_core::decode::Decode<'r, LibSql> for Text<T>
where
    T::Err: Display,
{
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        let text = match value.value() {
            libsql::Value::Text(s) => s.as_str(),
            other => {
                return Err(format!("cannot decode Text<T> from {:?}", other).into());
            }
        };
        T::from_str(text)
            .map(Text)
            .map_err(|e| format!("failed to parse Text<T>: {e}").into())
    }
}
