#![cfg(feature = "time")]

use libsql_sqlx::{LibSql, LibSqlConnectOptions, LibSqlConnection};
use sqlx_core::connection::ConnectOptions;
use sqlx_core::executor::Executor;
use sqlx_core::row::Row;
use sqlx_core::types::time::{Date, OffsetDateTime, PrimitiveDateTime, Time};

async fn memory_conn() -> LibSqlConnection {
    LibSqlConnectOptions::new_memory().connect().await.unwrap()
}

#[tokio::test]
async fn test_time_roundtrip_text_values() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE time_test (d TEXT, t TEXT, dt TEXT, odt TEXT)",
        ))
        .await
        .unwrap();

    let d = Date::from_calendar_date(2026, time::Month::March, 3).unwrap();
    let t = Time::from_hms_milli(10, 11, 12, 345).unwrap();
    let dt = PrimitiveDateTime::new(d, t);
    let odt = dt.assume_utc();

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>(
                "INSERT INTO time_test (d, t, dt, odt) VALUES (?, ?, ?, ?)",
            )
            .bind(d)
            .bind(t)
            .bind(dt)
            .bind(odt),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT d, t, dt, odt FROM time_test",
        ))
        .await
        .unwrap();

    let got_d: Date = row.get(0);
    let got_t: Time = row.get(1);
    let got_dt: PrimitiveDateTime = row.get(2);
    let got_odt: OffsetDateTime = row.get(3);

    assert_eq!(got_d, d);
    assert_eq!(got_t, t);
    assert_eq!(got_dt, dt);
    assert_eq!(got_odt, odt);
}

#[tokio::test]
async fn test_time_decode_unix_epoch_integer() {
    let mut conn = memory_conn().await;

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>("SELECT 0"))
        .await
        .unwrap();

    let dt: OffsetDateTime = row.get(0);
    assert_eq!(dt.unix_timestamp(), 0);
}
