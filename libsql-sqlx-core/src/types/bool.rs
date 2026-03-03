use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl sqlx_core::types::Type<LibSql> for bool {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Bool)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(
            ty.data_type(),
            LibSqlDataType::Bool
                | LibSqlDataType::Integer
                | LibSqlDataType::Int4
                | LibSqlDataType::Null
        )
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for bool {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Integer(if *self { 1 } else { 0 }));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for bool {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Integer(i) => Ok(*i != 0),
            libsql::Value::Real(f) => Ok(*f != 0.0),
            libsql::Value::Text(s) => match s.as_str() {
                "true" | "TRUE" | "1" => Ok(true),
                "false" | "FALSE" | "0" => Ok(false),
                _ => Err(format!("cannot decode bool from text: {s}").into()),
            },
            other => Err(format!("cannot decode bool from {:?}", other).into()),
        }
    }
}
