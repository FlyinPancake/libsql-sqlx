#![cfg(feature = "migrate")]

use std::borrow::Cow;
use std::time::{SystemTime, UNIX_EPOCH};

use libsql_sqlx::{LibSql, LibSqlConnectOptions};
use sqlx_core::connection::ConnectOptions;
use sqlx_core::executor::Executor;
use sqlx_core::migrate::{Migrate, MigrateDatabase, Migration, MigrationType};

fn temp_db_url() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("libsql:///tmp/libsql-sqlx-migrate-{nanos}.db")
}

#[tokio::test]
async fn test_migrate_database_local_file_lifecycle() {
    let url = temp_db_url();

    assert!(
        !<LibSql as MigrateDatabase>::database_exists(&url)
            .await
            .unwrap()
    );

    <LibSql as MigrateDatabase>::create_database(&url)
        .await
        .unwrap();
    assert!(
        <LibSql as MigrateDatabase>::database_exists(&url)
            .await
            .unwrap()
    );

    <LibSql as MigrateDatabase>::drop_database(&url)
        .await
        .unwrap();
    assert!(
        !<LibSql as MigrateDatabase>::database_exists(&url)
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn test_migrate_apply_and_revert() {
    let mut conn = LibSqlConnectOptions::new_memory().connect().await.unwrap();

    conn.ensure_migrations_table().await.unwrap();

    let migration = Migration::new(
        1,
        Cow::Borrowed("create_test_table"),
        MigrationType::Simple,
        Cow::Borrowed("CREATE TABLE _migrate_apply_test (id INTEGER PRIMARY KEY, v TEXT);"),
        false,
    );

    let elapsed = conn.apply(&migration).await.unwrap();
    assert!(elapsed.as_nanos() > 0);

    let applied = conn.list_applied_migrations().await.unwrap();
    assert_eq!(applied.len(), 1);
    assert_eq!(applied[0].version, 1);

    conn.revert(&Migration::new(
        1,
        Cow::Borrowed("drop_test_table"),
        MigrationType::Simple,
        Cow::Borrowed("DROP TABLE _migrate_apply_test;"),
        false,
    ))
    .await
    .unwrap();

    let applied = conn.list_applied_migrations().await.unwrap();
    assert!(applied.is_empty());

    // Ensure normal query execution still works post-migration operations.
    (&mut conn)
        .fetch_optional(sqlx_core::query::query::<LibSql>("SELECT 1"))
        .await
        .unwrap();
}
