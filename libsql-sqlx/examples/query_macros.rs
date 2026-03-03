#[cfg(feature = "macros")]
use libsql_sqlx::LibSqlConnection;
#[cfg(feature = "macros")]
use sqlx::Connection;

#[cfg(feature = "macros")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = LibSqlConnection::connect("libsql:///tmp/libsql-sqlx-query-macros.db").await?;

    let row = libsql_sqlx::query!(r#"SELECT 1 as "id: i32""#)
        .fetch_one(&mut conn)
        .await?;
    let id: Option<i32> = row.id;
    println!("id={id:?}");

    conn.close().await?;
    Ok(())
}

#[cfg(not(feature = "macros"))]
fn main() {}
