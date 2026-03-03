use sqlx_core::types::time::{Date, OffsetDateTime, PrimitiveDateTime, Time};
use time::format_description::{BorrowedFormatItem, well_known::Rfc3339};
use time::macros::format_description as fd;

use crate::arguments::LibSqlArgumentValue;
use crate::database::LibSql;
use crate::type_info::{LibSqlDataType, LibSqlTypeInfo};
use crate::value::LibSqlValueRef;

impl sqlx_core::types::Type<LibSql> for OffsetDateTime {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Datetime)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        <PrimitiveDateTime as sqlx_core::types::Type<LibSql>>::compatible(ty)
    }
}

impl sqlx_core::types::Type<LibSql> for PrimitiveDateTime {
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
        )
    }
}

impl sqlx_core::types::Type<LibSql> for Date {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Date)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(ty.data_type(), LibSqlDataType::Date | LibSqlDataType::Text)
    }
}

impl sqlx_core::types::Type<LibSql> for Time {
    fn type_info() -> LibSqlTypeInfo {
        LibSqlTypeInfo::new(LibSqlDataType::Time)
    }

    fn compatible(ty: &LibSqlTypeInfo) -> bool {
        matches!(ty.data_type(), LibSqlDataType::Time | LibSqlDataType::Text)
    }
}

impl sqlx_core::encode::Encode<'_, LibSql> for OffsetDateTime {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        <String as sqlx_core::encode::Encode<LibSql>>::encode(self.format(&Rfc3339)?, buf)
    }
}

impl sqlx_core::encode::Encode<'_, LibSql> for PrimitiveDateTime {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        let format = fd!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond]");
        <String as sqlx_core::encode::Encode<LibSql>>::encode(self.format(&format)?, buf)
    }
}

impl sqlx_core::encode::Encode<'_, LibSql> for Date {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        let format = fd!("[year]-[month]-[day]");
        <String as sqlx_core::encode::Encode<LibSql>>::encode(self.format(&format)?, buf)
    }
}

impl sqlx_core::encode::Encode<'_, LibSql> for Time {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<LibSqlArgumentValue<'_>>,
    ) -> Result<sqlx_core::encode::IsNull, sqlx_core::error::BoxDynError> {
        let format = fd!("[hour]:[minute]:[second].[subsecond]");
        <String as sqlx_core::encode::Encode<LibSql>>::encode(self.format(&format)?, buf)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for OffsetDateTime {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        decode_offset_datetime(value)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for PrimitiveDateTime {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        decode_datetime(value)
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for Date {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        match value.value() {
            libsql::Value::Text(s) => Ok(Date::parse(s, &fd!("[year]-[month]-[day]"))?),
            _ => Err("invalid date".into()),
        }
    }
}

impl<'r> sqlx_core::decode::Decode<'r, LibSql> for Time {
    fn decode(value: LibSqlValueRef<'r>) -> Result<Self, sqlx_core::error::BoxDynError> {
        let value = match value.value() {
            libsql::Value::Text(s) => s.as_str(),
            _ => return Err("invalid time".into()),
        };

        let sqlite_time_formats = &[
            fd!("[hour]:[minute]:[second].[subsecond]"),
            fd!("[hour]:[minute]:[second]"),
            fd!("[hour]:[minute]"),
        ];

        for format in sqlite_time_formats {
            if let Ok(dt) = Time::parse(value, format) {
                return Ok(dt);
            }
        }

        Err(format!("invalid time: {value}").into())
    }
}

fn decode_offset_datetime(
    value: LibSqlValueRef<'_>,
) -> Result<OffsetDateTime, sqlx_core::error::BoxDynError> {
    let dt = match value.value() {
        libsql::Value::Text(text) => decode_offset_datetime_from_text(text),
        libsql::Value::Integer(i) => Some(OffsetDateTime::from_unix_timestamp(*i)?),
        _ => None,
    };

    if let Some(dt) = dt {
        Ok(dt)
    } else {
        Err("invalid offset datetime".into())
    }
}

fn decode_offset_datetime_from_text(value: &str) -> Option<OffsetDateTime> {
    if let Ok(dt) = OffsetDateTime::parse(value, &Rfc3339) {
        return Some(dt);
    }

    if let Ok(dt) = OffsetDateTime::parse(value, formats::OFFSET_DATE_TIME) {
        return Some(dt);
    }

    if let Some(dt) = decode_datetime_from_text(value) {
        return Some(dt.assume_utc());
    }

    None
}

fn decode_datetime(
    value: LibSqlValueRef<'_>,
) -> Result<PrimitiveDateTime, sqlx_core::error::BoxDynError> {
    let dt = match value.value() {
        libsql::Value::Text(text) => decode_datetime_from_text(text),
        libsql::Value::Integer(i) => {
            let parsed = OffsetDateTime::from_unix_timestamp(*i)?;
            Some(PrimitiveDateTime::new(parsed.date(), parsed.time()))
        }
        _ => None,
    };

    if let Some(dt) = dt {
        Ok(dt)
    } else {
        Err("invalid datetime".into())
    }
}

fn decode_datetime_from_text(value: &str) -> Option<PrimitiveDateTime> {
    let default_format = fd!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond]");
    if let Ok(dt) = PrimitiveDateTime::parse(value, &default_format) {
        return Some(dt);
    }

    let formats = [
        BorrowedFormatItem::Compound(formats::PRIMITIVE_DATE_TIME_SPACE_SEPARATED),
        BorrowedFormatItem::Compound(formats::PRIMITIVE_DATE_TIME_T_SEPARATED),
    ];

    if let Ok(dt) = PrimitiveDateTime::parse(value, &BorrowedFormatItem::First(&formats)) {
        return Some(dt);
    }

    None
}

mod formats {
    use time::format_description::BorrowedFormatItem::{Component, Literal, Optional};
    use time::format_description::{BorrowedFormatItem, Component::*, modifier};

    const YEAR: BorrowedFormatItem<'_> = Component(Year({
        let mut value = modifier::Year::default();
        value.padding = modifier::Padding::Zero;
        value.repr = modifier::YearRepr::Full;
        value.iso_week_based = false;
        value.sign_is_mandatory = false;
        value
    }));

    const MONTH: BorrowedFormatItem<'_> = Component(Month({
        let mut value = modifier::Month::default();
        value.padding = modifier::Padding::Zero;
        value.repr = modifier::MonthRepr::Numerical;
        value.case_sensitive = true;
        value
    }));

    const DAY: BorrowedFormatItem<'_> = Component(Day({
        let mut value = modifier::Day::default();
        value.padding = modifier::Padding::Zero;
        value
    }));

    const HOUR: BorrowedFormatItem<'_> = Component(Hour({
        let mut value = modifier::Hour::default();
        value.padding = modifier::Padding::Zero;
        value.is_12_hour_clock = false;
        value
    }));

    const MINUTE: BorrowedFormatItem<'_> = Component(Minute({
        let mut value = modifier::Minute::default();
        value.padding = modifier::Padding::Zero;
        value
    }));

    const SECOND: BorrowedFormatItem<'_> = Component(Second({
        let mut value = modifier::Second::default();
        value.padding = modifier::Padding::Zero;
        value
    }));

    const SUBSECOND: BorrowedFormatItem<'_> = Component(Subsecond({
        let mut value = modifier::Subsecond::default();
        value.digits = modifier::SubsecondDigits::OneOrMore;
        value
    }));

    const OFFSET_HOUR: BorrowedFormatItem<'_> = Component(OffsetHour({
        let mut value = modifier::OffsetHour::default();
        value.sign_is_mandatory = true;
        value.padding = modifier::Padding::Zero;
        value
    }));

    const OFFSET_MINUTE: BorrowedFormatItem<'_> = Component(OffsetMinute({
        let mut value = modifier::OffsetMinute::default();
        value.padding = modifier::Padding::Zero;
        value
    }));

    pub(super) const OFFSET_DATE_TIME: &[BorrowedFormatItem<'_>] = {
        &[
            YEAR,
            Literal(b"-"),
            MONTH,
            Literal(b"-"),
            DAY,
            Optional(&Literal(b" ")),
            Optional(&Literal(b"T")),
            HOUR,
            Literal(b":"),
            MINUTE,
            Optional(&Literal(b":")),
            Optional(&SECOND),
            Optional(&Literal(b".")),
            Optional(&SUBSECOND),
            Optional(&OFFSET_HOUR),
            Optional(&Literal(b":")),
            Optional(&OFFSET_MINUTE),
        ]
    };

    pub(super) const PRIMITIVE_DATE_TIME_SPACE_SEPARATED: &[BorrowedFormatItem<'_>] = {
        &[
            YEAR,
            Literal(b"-"),
            MONTH,
            Literal(b"-"),
            DAY,
            Literal(b" "),
            HOUR,
            Literal(b":"),
            MINUTE,
            Optional(&Literal(b":")),
            Optional(&SECOND),
            Optional(&Literal(b".")),
            Optional(&SUBSECOND),
            Optional(&Literal(b"Z")),
        ]
    };

    pub(super) const PRIMITIVE_DATE_TIME_T_SEPARATED: &[BorrowedFormatItem<'_>] = {
        &[
            YEAR,
            Literal(b"-"),
            MONTH,
            Literal(b"-"),
            DAY,
            Literal(b"T"),
            HOUR,
            Literal(b":"),
            MINUTE,
            Optional(&Literal(b":")),
            Optional(&SECOND),
            Optional(&Literal(b".")),
            Optional(&SUBSECOND),
            Optional(&Literal(b"Z")),
        ]
    };
}
