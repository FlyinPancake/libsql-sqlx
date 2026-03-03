#![cfg(feature = "json")]

use libsql_sqlx::{LibSql, LibSqlConnectOptions, LibSqlConnection};
use serde::{Deserialize, Serialize};
use sqlx_core::connection::ConnectOptions;
use sqlx_core::executor::Executor;
use sqlx_core::row::Row;
use sqlx_core::types::Json;

async fn memory_conn() -> LibSqlConnection {
    LibSqlConnectOptions::new_memory().connect().await.unwrap()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Payload {
    name: String,
    count: i32,
}

#[tokio::test]
async fn test_json_roundtrip() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE json_test (data TEXT)",
        ))
        .await
        .unwrap();

    let payload = Payload {
        name: "hello".to_string(),
        count: 42,
    };

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO json_test (data) VALUES (?)")
                .bind(Json(payload.clone())),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT data FROM json_test",
        ))
        .await
        .unwrap();

    let got: Json<Payload> = row.get(0);
    assert_eq!(got.0, payload);
}
