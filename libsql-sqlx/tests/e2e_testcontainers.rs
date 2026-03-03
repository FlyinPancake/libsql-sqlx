use std::time::{Duration, SystemTime, UNIX_EPOCH};

use libsql_sqlx::{LibSql, LibSqlConnectOptions};
use sqlx_core::connection::ConnectOptions;
use sqlx_core::executor::Executor;
use sqlx_core::row::Row;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::GenericImage;

fn unique_path(suffix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time went backwards")
        .as_nanos();
    std::env::temp_dir()
        .join(format!("libsql-sqlx-{suffix}-{nanos}.db"))
        .display()
        .to_string()
}

#[tokio::test]
#[ignore = "requires Docker + ghcr image pull"]
async fn test_remote_query_against_sqld_container() {
    let image = GenericImage::new("ghcr.io/tursodatabase/libsql-server", "latest")
        .with_exposed_port(8080.tcp())
        .with_wait_for(WaitFor::seconds(2));

    let container = image.start().await.expect("failed to start sqld container");
    let port = container
        .get_host_port_ipv4(8080)
        .await
        .expect("failed to get mapped port");

    // Use plain HTTP for local sqld container (no TLS).
    let remote_url = format!("http://127.0.0.1:{port}");
    let mut conn = LibSqlConnectOptions::new_remote(remote_url, "")
        .connect()
        .await
        .expect("failed to connect remotely");

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE IF NOT EXISTS tc_remote (id INTEGER PRIMARY KEY, name TEXT NOT NULL)",
        ))
        .await
        .expect("create table failed");

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO tc_remote (name) VALUES (?)")
                .bind("alice"),
        )
        .await
        .expect("insert failed");

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT COUNT(*) FROM tc_remote",
        ))
        .await
        .expect("select failed");
    let count: i64 = row.get(0);
    assert_eq!(count, 1);

    drop(container);
}

#[tokio::test]
#[ignore = "requires Docker + ghcr image pull"]
async fn test_replica_manual_sync_against_sqld_container() {
    let image = GenericImage::new("ghcr.io/tursodatabase/libsql-server", "latest")
        .with_exposed_port(8080.tcp())
        .with_wait_for(WaitFor::seconds(2));

    let container = image.start().await.expect("failed to start sqld container");
    let port = container
        .get_host_port_ipv4(8080)
        .await
        .expect("failed to get mapped port");

    // Use plain HTTP for local sqld container (no TLS).
    let remote_url = format!("http://127.0.0.1:{port}");

    // Seed data on remote primary.
    let mut remote_conn = LibSqlConnectOptions::new_remote(remote_url.clone(), "")
        .connect()
        .await
        .expect("failed to connect remotely");
    (&mut remote_conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE IF NOT EXISTS tc_replica (id INTEGER PRIMARY KEY, v TEXT NOT NULL)",
        ))
        .await
        .expect("create table failed");
    (&mut remote_conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO tc_replica (v) VALUES (?)")
                .bind("from-primary"),
        )
        .await
        .expect("insert failed");

    let local_path = unique_path("replica");
    let mut replica_conn = LibSqlConnectOptions::new_replica(remote_url, "", local_path.clone())
        .connect()
        .await
        .expect("failed to connect replica");

    let sync_result = replica_conn.sync().await.expect("manual sync failed");
    assert!(sync_result.frames_synced >= 1);

    // Retry a few times to avoid flakiness right after sync.
    let mut last_err = None;
    for _ in 0..10 {
        match (&mut replica_conn)
            .fetch_one(sqlx_core::query::query::<LibSql>(
                "SELECT COUNT(*) FROM tc_replica",
            ))
            .await
        {
            Ok(row) => {
                let count: i64 = row.get(0);
                assert_eq!(count, 1);
                last_err = None;
                break;
            }
            Err(e) => {
                last_err = Some(e);
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
    }

    if let Some(e) = last_err {
        panic!("replica query did not succeed after sync: {e}");
    }

    let _ = tokio::fs::remove_file(local_path).await;
    drop(container);
}
