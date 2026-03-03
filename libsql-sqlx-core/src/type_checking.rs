use crate::database::LibSql;

impl_type_checking!(
    LibSql {
        bool,
        i8,
        i16,
        i32,
        i64,
        u8,
        u16,
        u32,
        f32,
        f64,
        String,
        Vec<u8>,

        #[cfg(all(feature = "chrono", not(feature = "time")))]
        sqlx_core::types::chrono::NaiveDate,

        #[cfg(all(feature = "chrono", not(feature = "time")))]
        sqlx_core::types::chrono::NaiveDateTime,

        #[cfg(all(feature = "chrono", not(feature = "time")))]
        sqlx_core::types::chrono::DateTime<sqlx_core::types::chrono::Utc> | sqlx_core::types::chrono::DateTime<_>,

        #[cfg(feature = "time")]
        sqlx_core::types::time::OffsetDateTime,

        #[cfg(feature = "time")]
        sqlx_core::types::time::PrimitiveDateTime,

        #[cfg(feature = "time")]
        sqlx_core::types::time::Date,

        #[cfg(feature = "uuid")]
        sqlx_core::types::Uuid,
    },
    ParamChecking::Weak,
    feature-types: _info => None,
);
