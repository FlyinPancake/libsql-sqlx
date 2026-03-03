impl sqlx_macros_core::database::DatabaseExt for crate::LibSql {
    const DATABASE_PATH: &'static str = "::libsql_sqlx::LibSql";
    const ROW_PATH: &'static str = "::libsql_sqlx::LibSqlRow";

    fn describe_blocking(
        query: &str,
        database_url: &str,
    ) -> sqlx_core::Result<sqlx_core::describe::Describe<Self>> {
        crate::describe_blocking(query, database_url)
    }
}
