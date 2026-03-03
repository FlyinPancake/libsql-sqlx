#![cfg(feature = "uuid")]

use libsql_sqlx::{LibSql, LibSqlConnectOptions, LibSqlConnection};
use sqlx_core::connection::ConnectOptions;
use sqlx_core::executor::Executor;
use sqlx_core::row::Row;
use sqlx_core::types::uuid::{Uuid, fmt::Hyphenated, fmt::Simple};

async fn memory_conn() -> LibSqlConnection {
    LibSqlConnectOptions::new_memory().connect().await.unwrap()
}

#[tokio::test]
async fn test_uuid_blob_roundtrip() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE uuid_test (id BLOB)",
        ))
        .await
        .unwrap();

    let id = Uuid::parse_str("2f7b89d9-a7aa-4f8a-9308-e1f9de0f4d6a").unwrap();

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO uuid_test (id) VALUES (?)").bind(id),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT id FROM uuid_test",
        ))
        .await
        .unwrap();

    let got: Uuid = row.get(0);
    assert_eq!(got, id);
}

#[tokio::test]
async fn test_uuid_text_formats() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE uuid_text_test (h TEXT, s TEXT)",
        ))
        .await
        .unwrap();

    let id = Uuid::parse_str("7b2f58b4-66ea-40d2-adf3-cd96d8784a0e").unwrap();
    let h = id.hyphenated();
    let s = id.simple();

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO uuid_text_test (h, s) VALUES (?, ?)")
                .bind(h)
                .bind(s),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT h, s FROM uuid_text_test",
        ))
        .await
        .unwrap();

    let got_h: Hyphenated = row.get(0);
    let got_s: Simple = row.get(1);

    assert_eq!(got_h.to_string(), h.to_string());
    assert_eq!(got_s.to_string(), s.to_string());
}
