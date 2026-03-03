/// The result of executing a query on a libSQL database.
#[derive(Debug, Default)]
pub struct LibSqlQueryResult {
    pub(crate) changes: u64,
    pub(crate) last_insert_rowid: i64,
}

impl LibSqlQueryResult {
    /// Returns the number of rows affected by the query.
    pub fn rows_affected(&self) -> u64 {
        self.changes
    }

    /// Returns the ROWID of the last successful INSERT.
    pub fn last_insert_rowid(&self) -> i64 {
        self.last_insert_rowid
    }
}

impl Extend<LibSqlQueryResult> for LibSqlQueryResult {
    fn extend<T: IntoIterator<Item = LibSqlQueryResult>>(&mut self, iter: T) {
        for elem in iter {
            self.changes += elem.changes;
            self.last_insert_rowid = elem.last_insert_rowid;
        }
    }
}
