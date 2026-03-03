use std::path::Path;
use std::time::{Duration, Instant};

use futures_core::future::BoxFuture;
use sqlx_core::connection::{ConnectOptions, Connection};
use sqlx_core::executor::Executor;
use sqlx_core::migrate::{AppliedMigration, Migrate, MigrateDatabase, MigrateError, Migration};
use sqlx_core::row::Row;

use crate::database::LibSql;
use crate::options::LibSqlConnectionMode;
use crate::{LibSqlConnectOptions, LibSqlConnection};

impl MigrateDatabase for LibSql {
    fn create_database(url: &str) -> BoxFuture<'_, Result<(), sqlx_core::error::Error>> {
        Box::pin(async move {
            let opts: LibSqlConnectOptions = url.parse()?;

            if matches!(opts.mode, LibSqlConnectionMode::Memory) {
                return Ok(());
            }

            opts.connect().await?.close().await?;
            Ok(())
        })
    }

    fn database_exists(url: &str) -> BoxFuture<'_, Result<bool, sqlx_core::error::Error>> {
        Box::pin(async move {
            let opts: LibSqlConnectOptions = url.parse()?;

            match &opts.mode {
                LibSqlConnectionMode::Memory => Ok(true),
                LibSqlConnectionMode::Local { path } => Ok(Path::new(path).exists()),
                LibSqlConnectionMode::Replica { local_path, .. } => {
                    Ok(Path::new(local_path).exists())
                }
                LibSqlConnectionMode::Remote { .. } => {
                    let mut conn = opts.connect().await?;
                    conn.ping().await?;
                    conn.close().await?;
                    Ok(true)
                }
            }
        })
    }

    fn drop_database(url: &str) -> BoxFuture<'_, Result<(), sqlx_core::error::Error>> {
        Box::pin(async move {
            let opts: LibSqlConnectOptions = url.parse()?;

            match &opts.mode {
                LibSqlConnectionMode::Memory => Ok(()),
                LibSqlConnectionMode::Local { path } => {
                    if Path::new(path).exists() {
                        tokio::fs::remove_file(path).await?;
                    }
                    Ok(())
                }
                LibSqlConnectionMode::Replica { local_path, .. } => {
                    if Path::new(local_path).exists() {
                        tokio::fs::remove_file(local_path).await?;
                    }
                    Ok(())
                }
                LibSqlConnectionMode::Remote { .. } => Err(sqlx_core::error::Error::Configuration(
                    "dropping remote libSQL databases is not supported".into(),
                )),
            }
        })
    }
}

impl Migrate for LibSqlConnection {
    fn ensure_migrations_table(&mut self) -> BoxFuture<'_, Result<(), MigrateError>> {
        Box::pin(async move {
            self.execute(
                r#"
CREATE TABLE IF NOT EXISTS _sqlx_migrations (
    version BIGINT PRIMARY KEY,
    description TEXT NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN NOT NULL,
    checksum BLOB NOT NULL,
    execution_time BIGINT NOT NULL
);
                "#,
            )
            .await?;

            Ok(())
        })
    }

    fn dirty_version(&mut self) -> BoxFuture<'_, Result<Option<i64>, MigrateError>> {
        Box::pin(async move {
            let row = self
                .fetch_optional(
                    sqlx_core::query::query::<LibSql>(
                        "SELECT version FROM _sqlx_migrations WHERE success = false ORDER BY version LIMIT 1",
                    ),
                )
                .await?;

            Ok(row.map(|r| r.get::<i64, _>(0)))
        })
    }

    fn list_applied_migrations(
        &mut self,
    ) -> BoxFuture<'_, Result<Vec<AppliedMigration>, MigrateError>> {
        Box::pin(async move {
            let rows = self
                .fetch_all(sqlx_core::query::query::<LibSql>(
                    "SELECT version, checksum FROM _sqlx_migrations ORDER BY version",
                ))
                .await?;

            Ok(rows
                .into_iter()
                .map(|row| AppliedMigration {
                    version: row.get(0),
                    checksum: row.get::<Vec<u8>, _>(1).into(),
                })
                .collect())
        })
    }

    fn lock(&mut self) -> BoxFuture<'_, Result<(), MigrateError>> {
        Box::pin(async move { Ok(()) })
    }

    fn unlock(&mut self) -> BoxFuture<'_, Result<(), MigrateError>> {
        Box::pin(async move { Ok(()) })
    }

    fn apply<'e: 'm, 'm>(
        &'e mut self,
        migration: &'m Migration,
    ) -> BoxFuture<'m, Result<Duration, MigrateError>> {
        Box::pin(async move {
            let mut tx = self.begin().await?;
            let start = Instant::now();

            let _ = tx
                .execute(&*migration.sql)
                .await
                .map_err(|e| MigrateError::ExecuteMigration(e, migration.version))?;

            let _ = sqlx_core::query::query::<LibSql>(
                r#"
INSERT INTO _sqlx_migrations ( version, description, success, checksum, execution_time )
VALUES ( ?, ?, TRUE, ?, -1 )
                "#,
            )
            .bind(migration.version)
            .bind(&*migration.description)
            .bind(&*migration.checksum)
            .execute(&mut *tx)
            .await?;

            tx.commit().await?;

            let elapsed = start.elapsed();

            let _ = sqlx_core::query::query::<LibSql>(
                r#"
UPDATE _sqlx_migrations
SET execution_time = ?
WHERE version = ?
                "#,
            )
            .bind(elapsed.as_nanos() as i64)
            .bind(migration.version)
            .execute(self)
            .await?;

            Ok(elapsed)
        })
    }

    fn revert<'e: 'm, 'm>(
        &'e mut self,
        migration: &'m Migration,
    ) -> BoxFuture<'m, Result<Duration, MigrateError>> {
        Box::pin(async move {
            let mut tx = self.begin().await?;
            let start = Instant::now();

            let _ = tx.execute(&*migration.sql).await?;

            let _ =
                sqlx_core::query::query::<LibSql>("DELETE FROM _sqlx_migrations WHERE version = ?")
                    .bind(migration.version)
                    .execute(&mut *tx)
                    .await?;

            tx.commit().await?;

            Ok(start.elapsed())
        })
    }
}
