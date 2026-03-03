use std::fmt::Display;

use chrono::FixedOffset;
use chrono::{
    DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, Offset, SecondsFormat, TimeZone, Utc,
};

use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl<Tz: TimeZone> sqlx_core::types::Type<LibSql> for DateTime<Tz> {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Datetime)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        <NaiveDateTime as sqlx_core::types::Type<LibSql>>::compatible(ty)
    }
}

impl sqlx_core::types::Type<LibSql> for NaiveDateTime {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Datetime)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(
            ty.data_type(),
            LibSqlDataType::Datetime
                | LibSqlDataType::Text
                | LibSqlDataType::Date
                | LibSqlDataType::Time
                | LibSqlDataType::Integer
                | LibSqlDataType::Int4
                | LibSqlDataType::Real
        )
    }
}

impl sqlx_core::types::Type<LibSql> for NaiveDate {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Date)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(ty.data_type(), LibSqlDataType::Date | LibSqlDataType::Text)
    }
}

impl sqlx_core::types::Type<LibSql> for NaiveTime {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Time)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(ty.data_type(), LibSqlDataType::Time | LibSqlDataType::Text)
    }
}

impl<Tz: TimeZone> sqlx_core::encode::Encode<'_, LibSql> for DateTime<Tz>
where
    Tz::Offset: Display,
{
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        <String as sqlx_core::encode::Encode<LibSql>>::encode(
            self.to_rfc3339_opts(SecondsFormat::AutoSi, false),
            buf,
        )
    }
}

impl sqlx_core::encode::Encode<'_, LibSql> for NaiveDateTime {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        <String as sqlx_core::encode::Encode<LibSql>>::encode(
            self.format("%F %T%.f").to_string(),
            buf,
        )
    }
}

impl sqlx_core::encode::Encode<'_, LibSql> for NaiveDate {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        <String as sqlx_core::encode::Encode<LibSql>>::encode(self.format("%F").to_string(), buf)
    }
}

impl sqlx_core::encode::Encode<'_, LibSql> for NaiveTime {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        <String as sqlx_core::encode::Encode<LibSql>>::encode(self.format("%T%.f").to_string(), buf)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for DateTime<Utc> {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        Ok(Utc.from_utc_datetime(&decode_datetime(value)?.naive_utc()))
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for DateTime<Local> {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        Ok(Local.from_utc_datetime(&decode_datetime(value)?.naive_utc()))
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for DateTime<FixedOffset> {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        decode_datetime(value)
    }
}

fn decode_datetime(
    value: LibSqlValueRef<'_>,
) -> Result<DateTime<FixedOffset>, sqlx_core::error::BoxDynError> {
    let dt = match value.value() {
        libsql::Value::Text(text) => decode_datetime_from_text(text),
        libsql::Value::Integer(i) => decode_datetime_from_int(*i),
        libsql::Value::Real(f) => decode_datetime_from_float(*f),
        _ => None,
    };

    if let Some(dt) = dt {
        Ok(dt)
    } else {
        Err("invalid datetime".into())
    }
}

fn decode_datetime_from_text(value: &str) -> Option<DateTime<FixedOffset>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(value) {
        return Some(dt);
    }

    let sqlite_datetime_formats = &[
        "%F %T%.f",
        "%F %R",
        "%F %RZ",
        "%F %R%:z",
        "%F %T%.fZ",
        "%F %T%.f%:z",
        "%FT%R",
        "%FT%RZ",
        "%FT%R%:z",
        "%FT%T%.f",
        "%FT%T%.fZ",
        "%FT%T%.f%:z",
    ];

    for format in sqlite_datetime_formats {
        if let Ok(dt) = DateTime::parse_from_str(value, format) {
            return Some(dt);
        }

        if let Ok(dt) = NaiveDateTime::parse_from_str(value, format) {
            return Some(Utc.fix().from_utc_datetime(&dt));
        }
    }

    None
}

fn decode_datetime_from_int(value: i64) -> Option<DateTime<FixedOffset>> {
    Utc.fix().timestamp_opt(value, 0).single()
}

fn decode_datetime_from_float(value: f64) -> Option<DateTime<FixedOffset>> {
    let epoch_in_julian_days = 2_440_587.5;
    let seconds_in_day = 86_400.0;
    let timestamp = (value - epoch_in_julian_days) * seconds_in_day;

    if !timestamp.is_finite() {
        return None;
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        let seconds = timestamp.trunc() as i64;
        let nanos = (timestamp.fract() * 1E9).abs() as u32;

        Utc.fix().timestamp_opt(seconds, nanos).single()
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for NaiveDateTime {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        Ok(decode_datetime(value)?.naive_local())
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for NaiveDate {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Text(s) => Ok(NaiveDate::parse_from_str(s, "%F")?),
            _ => Err("invalid date".into()),
        }
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for NaiveTime {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        let value = match value.value() {
            libsql::Value::Text(s) => s.as_str(),
            _ => return Err("invalid time".into()),
        };

        let sqlite_time_formats = &["%T.f", "%T%.f", "%R", "%RZ", "%T%.fZ", "%R%:z", "%T%.f%:z"];

        for format in sqlite_time_formats {
            if let Ok(dt) = NaiveTime::parse_from_str(value, format) {
                return Ok(dt);
            }
        }

        Err(format!("invalid time: {value}").into())
    }
}
