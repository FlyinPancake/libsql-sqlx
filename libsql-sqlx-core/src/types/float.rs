use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl sqlx_core::types::Type<LibSql> for f32 {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Real)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(
            ty.data_type(),
            LibSqlDataType::Real
                | LibSqlDataType::Integer
                | LibSqlDataType::Int4
                | LibSqlDataType::Bool
                | LibSqlDataType::Null
        )
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for f32 {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Real(*self as f64));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for f32 {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Real(f) => Ok(*f as f32),
            libsql::Value::Integer(i) => Ok(*i as f32),
            libsql::Value::Text(s) => s
                .parse::<f32>()
                .map_err(|e| Box::new(e) as sqlx_core::error::BoxDynError),
            other => Err(format!("cannot decode f32 from {:?}", other).into()),
        }
    }
}

impl sqlx_core::types::Type<LibSql> for f64 {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Real)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(
            ty.data_type(),
            LibSqlDataType::Real
                | LibSqlDataType::Integer
                | LibSqlDataType::Int4
                | LibSqlDataType::Bool
                | LibSqlDataType::Null
        )
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for f64 {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Real(*self));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for f64 {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Real(f) => Ok(*f),
            libsql::Value::Integer(i) => Ok(*i as f64),
            libsql::Value::Text(s) => s
                .parse::<f64>()
                .map_err(|e| Box::new(e) as sqlx_core::error::BoxDynError),
            other => Err(format!("cannot decode f64 from {:?}", other).into()),
        }
    }
}
