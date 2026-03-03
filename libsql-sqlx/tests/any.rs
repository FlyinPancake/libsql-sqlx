#![cfg(feature = "any")]

use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use sqlx_core::any::{self, AnyConnection};
use sqlx_core::connection::Connection;
use sqlx_core::executor::Executor;
use sqlx_core::row::Row;

static INSTALL: Once = Once::new();

fn install_driver_once() {
    INSTALL.call_once(|| {
        any::driver::install_drivers(&[libsql_sqlx_core::any::DRIVER]).unwrap();
    });
}

#[tokio::test]
async fn test_any_connection_basic_querying() {
    install_driver_once();

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let url = format!("libsql:///tmp/libsql-sqlx-any-{nanos}.db");

    let mut conn = AnyConnection::connect(&url)
        .await
        .expect("failed to connect AnyConnection");

    (&mut conn)
        .execute(sqlx_core::query::query(
            "CREATE TABLE any_test (id INTEGER PRIMARY KEY, name TEXT)",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(sqlx_core::query::query("INSERT INTO any_test (name) VALUES (?)").bind("alice"))
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query(
            "SELECT id, name FROM any_test LIMIT 1",
        ))
        .await
        .unwrap();

    let id: i64 = row.get(0);
    let name: String = row.get(1);
    assert_eq!(id, 1);
    assert_eq!(name, "alice");

    conn.close().await.unwrap();
}
