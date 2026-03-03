use sqlx_core::connection::ConnectOptions;
use sqlx_core::error::ErrorKind;
use sqlx_core::executor::Executor;

use libsql_sqlx::{LibSql, LibSqlConnectOptions, LibSqlConnection};

async fn memory_conn() -> LibSqlConnection {
    LibSqlConnectOptions::new_memory()
        .connect()
        .await
        .expect("failed to connect to in-memory libsql")
}

fn assert_db_error_kind(err: sqlx_core::error::Error, expected: ErrorKind) {
    match err {
        sqlx_core::error::Error::Database(db_err) => {
            assert_eq!(
                db_err.kind(),
                expected,
                "expected {:?}, got {:?} — message: {}",
                expected,
                db_err.kind(),
                db_err.message()
            );
        }
        other => panic!("expected Database error, got: {other}"),
    }
}

#[tokio::test]
async fn test_unique_violation() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE unique_test (id INTEGER PRIMARY KEY, name TEXT UNIQUE)",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO unique_test (name) VALUES ('Alice')",
        ))
        .await
        .unwrap();

    let err = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO unique_test (name) VALUES ('Alice')",
        ))
        .await
        .unwrap_err();

    assert_db_error_kind(err, ErrorKind::UniqueViolation);
}

#[tokio::test]
async fn test_primary_key_violation() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE pk_test (id INTEGER PRIMARY KEY)",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO pk_test (id) VALUES (1)",
        ))
        .await
        .unwrap();

    let err = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO pk_test (id) VALUES (1)",
        ))
        .await
        .unwrap_err();

    assert_db_error_kind(err, ErrorKind::UniqueViolation);
}

#[tokio::test]
async fn test_not_null_violation() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE notnull_test (id INTEGER PRIMARY KEY, name TEXT NOT NULL)",
        ))
        .await
        .unwrap();

    let err = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO notnull_test (name) VALUES (NULL)",
        ))
        .await
        .unwrap_err();

    assert_db_error_kind(err, ErrorKind::NotNullViolation);
}

#[tokio::test]
async fn test_foreign_key_violation() {
    let mut conn = memory_conn().await;

    // Enable foreign key enforcement
    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "PRAGMA foreign_keys = ON",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE parent (id INTEGER PRIMARY KEY)",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE child (id INTEGER PRIMARY KEY, parent_id INTEGER REFERENCES parent(id))",
        ))
        .await
        .unwrap();

    let err = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO child (parent_id) VALUES (999)",
        ))
        .await
        .unwrap_err();

    assert_db_error_kind(err, ErrorKind::ForeignKeyViolation);
}

#[tokio::test]
async fn test_check_violation() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE check_test (id INTEGER PRIMARY KEY, age INTEGER CHECK(age >= 0))",
        ))
        .await
        .unwrap();

    let err = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO check_test (age) VALUES (-1)",
        ))
        .await
        .unwrap_err();

    assert_db_error_kind(err, ErrorKind::CheckViolation);
}

#[tokio::test]
async fn test_error_code_is_present() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE code_test (id INTEGER PRIMARY KEY, name TEXT UNIQUE)",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO code_test (name) VALUES ('x')",
        ))
        .await
        .unwrap();

    let err = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO code_test (name) VALUES ('x')",
        ))
        .await
        .unwrap_err();

    match err {
        sqlx_core::error::Error::Database(db_err) => {
            let code = db_err.code();
            assert!(code.is_some(), "error code should be present");
            // SQLITE_CONSTRAINT_UNIQUE = 2067
            assert_eq!(code.unwrap().as_ref(), "2067");
        }
        other => panic!("expected Database error, got: {other}"),
    }
}
