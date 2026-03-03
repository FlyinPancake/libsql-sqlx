use sqlx_core::column::Column;
use sqlx_core::connection::{ConnectOptions, Connection};
use sqlx_core::executor::Executor;
use sqlx_core::row::Row;

use libsql_sqlx::{LibSql, LibSqlConnectOptions, LibSqlConnection};

/// Helper to create an in-memory connection.
async fn memory_conn() -> LibSqlConnection {
    LibSqlConnectOptions::new_memory()
        .connect()
        .await
        .expect("failed to connect to in-memory libsql")
}

#[tokio::test]
async fn test_connect_memory() {
    let mut conn = memory_conn().await;
    conn.ping().await.expect("ping failed");
    conn.close().await.expect("close failed");
}

#[tokio::test]
async fn test_connect_from_url() {
    let opts: LibSqlConnectOptions = "libsql://:memory:".parse().expect("failed to parse URL");
    let mut conn = opts.connect().await.expect("failed to connect");
    conn.ping().await.expect("ping failed");
    conn.close().await.expect("close failed");
}

#[tokio::test]
async fn test_manual_sync_on_memory_returns_error() {
    let conn = memory_conn().await;
    let result = conn.sync().await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_execute_create_insert_select() {
    let mut conn = memory_conn().await;

    // Create table
    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE test (id INTEGER PRIMARY KEY, name TEXT NOT NULL, score REAL)",
        ))
        .await
        .expect("CREATE TABLE failed");

    // Insert rows
    let result = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO test (name, score) VALUES ('Alice', 95.5)",
        ))
        .await
        .expect("INSERT failed");
    assert_eq!(result.rows_affected(), 1);

    let result = (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "INSERT INTO test (name, score) VALUES ('Bob', 87.3)",
        ))
        .await
        .expect("INSERT failed");
    assert_eq!(result.rows_affected(), 1);

    // Select all rows
    let rows = (&mut conn)
        .fetch_all(sqlx_core::query::query::<LibSql>(
            "SELECT id, name, score FROM test ORDER BY id",
        ))
        .await
        .expect("SELECT failed");

    assert_eq!(rows.len(), 2);

    // Check first row
    let name: String = rows[0].get(1);
    assert_eq!(name, "Alice");
    let score: f64 = rows[0].get(2);
    assert!((score - 95.5).abs() < f64::EPSILON);

    // Check second row by column name
    let name: String = rows[1].get("name");
    assert_eq!(name, "Bob");
}

#[tokio::test]
async fn test_parameterized_query() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE params_test (id INTEGER PRIMARY KEY, value TEXT)",
        ))
        .await
        .unwrap();

    // Insert with parameters
    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO params_test (value) VALUES (?)")
                .bind("hello world"),
        )
        .await
        .unwrap();

    // Select with parameters
    let row = (&mut conn)
        .fetch_one(
            sqlx_core::query::query::<LibSql>("SELECT value FROM params_test WHERE value = ?")
                .bind("hello world"),
        )
        .await
        .unwrap();

    let value: String = row.get(0);
    assert_eq!(value, "hello world");
}

#[tokio::test]
async fn test_fetch_optional_none() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE empty_table (id INTEGER PRIMARY KEY)",
        ))
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_optional(sqlx_core::query::query::<LibSql>(
            "SELECT * FROM empty_table",
        ))
        .await
        .unwrap();

    assert!(row.is_none());
}

#[tokio::test]
async fn test_type_bool() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE bool_test (val INTEGER)",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO bool_test (val) VALUES (?)").bind(true),
        )
        .await
        .unwrap();

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO bool_test (val) VALUES (?)").bind(false),
        )
        .await
        .unwrap();

    let rows = (&mut conn)
        .fetch_all(sqlx_core::query::query::<LibSql>(
            "SELECT val FROM bool_test ORDER BY rowid",
        ))
        .await
        .unwrap();

    let v1: bool = rows[0].get(0);
    let v2: bool = rows[1].get(0);
    assert!(v1);
    assert!(!v2);
}

#[tokio::test]
async fn test_type_integers() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE int_test (val INTEGER)",
        ))
        .await
        .unwrap();

    let test_val: i64 = 42;
    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO int_test (val) VALUES (?)")
                .bind(test_val),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT val FROM int_test",
        ))
        .await
        .unwrap();

    let val: i64 = row.get(0);
    assert_eq!(val, 42);

    let val: i32 = row.get(0);
    assert_eq!(val, 42);
}

#[tokio::test]
async fn test_type_blob() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE blob_test (data BLOB)",
        ))
        .await
        .unwrap();

    let data = vec![0u8, 1, 2, 3, 255];
    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO blob_test (data) VALUES (?)")
                .bind(data.clone()),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT data FROM blob_test",
        ))
        .await
        .unwrap();

    let result: Vec<u8> = row.get(0);
    assert_eq!(result, data);
}

#[tokio::test]
async fn test_transaction_commit() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE tx_test (val INTEGER)",
        ))
        .await
        .unwrap();

    // Begin transaction, insert, commit
    {
        let mut tx = conn.begin().await.unwrap();
        (&mut *tx)
            .execute(sqlx_core::query::query::<LibSql>(
                "INSERT INTO tx_test (val) VALUES (1)",
            ))
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    // Should see the row
    let rows = (&mut conn)
        .fetch_all(sqlx_core::query::query::<LibSql>("SELECT val FROM tx_test"))
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
}

#[tokio::test]
async fn test_transaction_rollback() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE tx_rb_test (val INTEGER)",
        ))
        .await
        .unwrap();

    // Begin transaction, insert, rollback
    {
        let mut tx = conn.begin().await.unwrap();
        (&mut *tx)
            .execute(sqlx_core::query::query::<LibSql>(
                "INSERT INTO tx_rb_test (val) VALUES (1)",
            ))
            .await
            .unwrap();
        tx.rollback().await.unwrap();
    }

    // Should NOT see the row
    let rows = (&mut conn)
        .fetch_all(sqlx_core::query::query::<LibSql>(
            "SELECT val FROM tx_rb_test",
        ))
        .await
        .unwrap();
    assert_eq!(rows.len(), 0);
}

#[tokio::test]
async fn test_describe() {
    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE describe_test (id INTEGER PRIMARY KEY, name TEXT NOT NULL, score REAL)",
        ))
        .await
        .unwrap();

    let describe = (&mut conn)
        .describe("SELECT id, name, score FROM describe_test WHERE id = ?")
        .await
        .unwrap();

    assert_eq!(describe.columns.len(), 3);
    assert_eq!(describe.columns[0].name(), "id");
    assert_eq!(describe.columns[1].name(), "name");
    assert_eq!(describe.columns[2].name(), "score");

    // Parameter count should be 1
    match describe.parameters {
        Some(either::Either::Right(count)) => assert_eq!(count, 1),
        _ => panic!("expected parameter count"),
    }
}

#[tokio::test]
async fn test_prepare() {
    use sqlx_core::statement::Statement;

    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE prep_test (id INTEGER PRIMARY KEY, name TEXT)",
        ))
        .await
        .unwrap();

    let stmt = (&mut conn)
        .prepare("SELECT id, name FROM prep_test WHERE id = ?")
        .await
        .unwrap();

    assert_eq!(stmt.sql(), "SELECT id, name FROM prep_test WHERE id = ?");

    let columns = stmt.columns();
    assert_eq!(columns.len(), 2);
    assert_eq!(columns[0].name(), "id");
    assert_eq!(columns[1].name(), "name");
}

#[tokio::test]
async fn test_pool() {
    use sqlx_core::pool::PoolOptions;

    let pool = PoolOptions::<LibSql>::new()
        .max_connections(5)
        .connect("libsql://:memory:")
        .await
        .expect("failed to create pool");

    let mut conn = pool.acquire().await.expect("failed to acquire connection");

    (&mut *conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE pool_test (id INTEGER PRIMARY KEY)",
        ))
        .await
        .expect("CREATE TABLE failed");

    conn.close().await.ok();
    pool.close().await;
}

#[derive(Debug, PartialEq, Eq)]
struct WrappedInt(i32);

impl std::fmt::Display for WrappedInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for WrappedInt {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}

#[tokio::test]
async fn test_type_text_adapter() {
    use sqlx_core::types::Text;

    let mut conn = memory_conn().await;

    (&mut conn)
        .execute(sqlx_core::query::query::<LibSql>(
            "CREATE TABLE text_adapter_test (val TEXT)",
        ))
        .await
        .unwrap();

    (&mut conn)
        .execute(
            sqlx_core::query::query::<LibSql>("INSERT INTO text_adapter_test (val) VALUES (?)")
                .bind(Text(WrappedInt(123))),
        )
        .await
        .unwrap();

    let row = (&mut conn)
        .fetch_one(sqlx_core::query::query::<LibSql>(
            "SELECT val FROM text_adapter_test",
        ))
        .await
        .unwrap();

    let value: Text<WrappedInt> = row.get(0);
    assert_eq!(value.0, WrappedInt(123));
}
