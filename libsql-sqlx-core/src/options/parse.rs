use std::str::FromStr;

use crate::options::{LibSqlConnectOptions, LibSqlConnectionMode};

impl FromStr for LibSqlConnectOptions {
    type Err = sqlx_core::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Handle special case: libsql://:memory: — the url crate can't parse
        // `:memory:` as a host because of the colons.
        let stripped = s
            .strip_prefix("libsql://")
            .or_else(|| s.strip_prefix("libsql:"));
        if let Some(rest) = stripped
            && (rest == ":memory:" || rest == "/:memory:")
        {
            return Ok(LibSqlConnectOptions::new_memory());
        }

        let url =
            url::Url::parse(s).map_err(|e| sqlx_core::error::Error::Configuration(e.into()))?;

        Self::from_url(&url)
    }
}

impl LibSqlConnectOptions {
    /// Parse a [`url::Url`] into connection options.
    pub fn from_url(url: &url::Url) -> Result<Self, sqlx_core::error::Error> {
        let scheme = url.scheme();
        if scheme != "libsql" {
            return Err(sqlx_core::error::Error::Configuration(
                format!("unsupported URL scheme: {scheme}, expected 'libsql'").into(),
            ));
        }

        // Collect query parameters
        let params: std::collections::HashMap<String, String> =
            url.query_pairs().into_owned().collect();

        let auth_token = params
            .get("authToken")
            .cloned()
            .or_else(|| params.get("auth_token").cloned())
            .unwrap_or_default();

        let local_replica = params
            .get("localReplica")
            .cloned()
            .or_else(|| params.get("local_replica").cloned());

        let host = url.host_str().unwrap_or("");
        let path = url.path();

        // Check for in-memory variants
        if host == ":memory:"
            || (host.is_empty() && path == "/:memory:")
            || (host.is_empty() && path == ":memory:")
        {
            return Ok(Self {
                mode: LibSqlConnectionMode::Memory,
                log_settings: sqlx_core::connection::LogSettings::default(),
                statement_cache_capacity: 100,
            });
        }

        let mode = if host.is_empty() || host == "localhost" || host == "." {
            // Local file database — path is the file path
            let file_path = if path.is_empty() || path == "/" {
                return Err(sqlx_core::error::Error::Configuration(
                    "no database path specified in libsql:// URL".into(),
                ));
            } else {
                // URL path starts with /, which is the actual filesystem path
                percent_encoding::percent_decode_str(path)
                    .decode_utf8()
                    .map_err(|e| sqlx_core::error::Error::Configuration(e.into()))?
                    .into_owned()
            };
            LibSqlConnectionMode::Local { path: file_path }
        } else if local_replica.is_some() {
            // Remote host with localReplica param = embedded replica mode
            let remote_url = format!("libsql://{}{}", host, path);
            LibSqlConnectionMode::Replica {
                url: remote_url,
                auth_token,
                local_path: local_replica.unwrap(),
                sync_interval: params
                    .get("syncInterval")
                    .or_else(|| params.get("sync_interval"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(std::time::Duration::from_secs),
            }
        } else {
            // Remote host without localReplica = pure remote mode
            let remote_url = format!("libsql://{}{}", host, path);
            LibSqlConnectionMode::Remote {
                url: remote_url,
                auth_token,
            }
        };

        Ok(Self {
            mode,
            log_settings: sqlx_core::connection::LogSettings::default(),
            statement_cache_capacity: 100,
        })
    }
}
