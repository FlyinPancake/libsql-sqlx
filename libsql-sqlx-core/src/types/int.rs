use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

macro_rules! impl_int_type {
    ($ty:ty) => {
        impl sqlx_core::types::Type<LibSql> for $ty {
            fn type_info() -> LibSqlTypeInfo {
                LibSqlTypeInfo::new(LibSqlDataType::Integer)
            }

            fn compatible(ty: &LibSqlTypeInfo) -> bool {
                matches!(
                    ty.data_type(),
                    LibSqlDataType::Integer
                        | LibSqlDataType::Int4
                        | LibSqlDataType::Bool
                        | LibSqlDataType::Null
                )
            }
        }

        impl<'q> sqlx_core::encode::Encode<'q, LibSql> for $ty {
            fn encode_by_ref(
                &self,
                buf: &mut Vec<LibSqlArgumentValue<'q>>,
            ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
                buf.push(LibSqlArgumentValue::Integer(*self as i64));
                Ok(sqlx_core::encode::IsNull::No)
            }
        }

        impl<'r> sqlx_core::decode::Decode<'r, LibSql> for $ty {
            fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
                match value.value() {
                    libsql::Value::Integer(i) => <$ty>::try_from(*i)
                        .map_err(|e| Box::new(e) as sqlx_core::error::BoxDynError),
                    libsql::Value::Real(f) => Ok(*f as $ty),
                    libsql::Value::Text(s) => s
                        .parse::<$ty>()
                        .map_err(|e| Box::new(e) as sqlx_core::error::BoxDynError),
                    other => {
                        Err(format!("cannot decode {} from {:?}", stringify!($ty), other).into())
                    }
                }
            }
        }
    };
}

impl_int_type!(i8);
impl_int_type!(i16);
impl_int_type!(i64);
impl_int_type!(u8);
impl_int_type!(u16);
impl_int_type!(u32);

impl sqlx_core::types::Type<LibSql> for i32 {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Int4)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(
            ty.data_type(),
            LibSqlDataType::Int4
                | LibSqlDataType::Integer
                | LibSqlDataType::Bool
                | LibSqlDataType::Null
        )
    }
}

impl<'q> sqlx_core::encode::Encode<'q, LibSql> for i32 {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'q>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        buf.push(LibSqlArgumentValue::Integer(*self as i64));
        Ok(sqlx_core::encode::IsNull::No)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for i32 {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Integer(i) => {
                i32::try_from(*i).map_err(|e| Box::new(e) as sqlx_core::error::BoxDynError)
            }
            libsql::Value::Real(f) => Ok(*f as i32),
            libsql::Value::Text(s) => s
                .parse::<i32>()
                .map_err(|e| Box::new(e) as sqlx_core::error::BoxDynError),
            other => Err(format!("cannot decode i32 from {:?}", other).into()),
        }
    }
}
