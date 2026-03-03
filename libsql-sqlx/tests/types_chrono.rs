#![cfg(feature = "chrono")]

use libsql_sqlx::{LibSql, LibSqlConnectOptions, LibSqlConnection};
use sqlx_core::connection::ConnectOptions;
use sqlx_core::executor::Executor;
use sqlx_core::row::Row;
use sqlx_core::types::chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};

async fn memory_conn() -> LibSqlConnection {
    LibSqlConnectOptions::new_memory().connect().await.unwrap()
}

#[tokio::test]
async fn test_chrono_roundtrip_text_values() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE chrono_test (d TEXT, t TEXT, dt TEXT, zdt TEXT)",
        ))
        .await
        .unwrap();

    let d = NaiveDate::from_ymd_opt(2026, 3, 3).unwrap();
    let t = NaiveTime::from_hms_milli_opt(10, 11, 12, 345).unwrap();
    let dt = NaiveDateTime::new(d, t);
    let zdt: DateTime<Utc> = DateTime::from_naive_utc_and_offset(dt, Utc);

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>(
                "INSERT INTO chrono_test (d, t, dt, zdt) VALUES (?, ?, ?, ?)",
            )
            .bind(d)
            .bind(t)
            .bind(dt)
            .bind(zdt),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT d, t, dt, zdt FROM chrono_test",
        ))
        .await
        .unwrap();

    let got_d: NaiveDate = row.get(0);
    let got_t: NaiveTime = row.get(1);
    let got_dt: NaiveDateTime = row.get(2);
    let got_zdt: DateTime<Utc> = row.get(3);

    assert_eq!(got_d, d);
    assert_eq!(got_t, t);
    assert_eq!(got_dt, dt);
    assert_eq!(got_zdt, zdt);
}

#[tokio::test]
async fn test_chrono_decode_unix_epoch_integer() {
    let mut conn = memory_conn().await;

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>("SELECT 0"))
        .await
        .unwrap();

    let dt: NaiveDateTime = row.get(0);
    assert_eq!(dt.and_utc().timestamp(), 0);
}
