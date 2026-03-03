use std::time::Duration;

use futures_core::future::BoxFuture;
use log::LevelFilter;

use crate::connection::LibSqlConnection;
use crate::options::LibSqlConnectOptions;

impl sqlx_core::connection::ConnectOptions for LibSqlConnectOptions {
    type Connection = LibSqlConnection;

    fn from_url(url: &url::Url) -> Result<Self, sqlx_core::error::Error> {
        LibSqlConnectOptions::from_url(url)
    }

    fn connect(&self) -> BoxFuture<'_, Result<Self::Connection, sqlx_core::error::Error>>
    where
        Self::Connection: Sized,
    {
        Box::pin(async move { LibSqlConnection::establish(self).await })
    }

    fn log_statements(mut self, level: LevelFilter) -> Self {
        self.log_settings.statements_level = level;
        self
    }

    fn log_slow_statements(mut self, level: LevelFilter, duration: Duration) -> Self {
        self.log_settings.slow_statements_level = level;
        self.log_settings.slow_statements_duration = duration;
        self
    }
}
