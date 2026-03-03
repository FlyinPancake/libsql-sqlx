# SQLx Driver for Turso's libSQL — Implementation Plan

## Workspace Structure

```
libsql-sqlx/
├── Cargo.toml                    # Workspace root
├── libsql-sqlx-core/             # Core driver implementation
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── database.rs           # struct LibSql; impl Database
│       ├── connection/
│       │   ├── mod.rs            # LibSqlConnection
│       │   ├── establish.rs      # Connection establishment (local/remote/replica)
│       │   ├── executor.rs       # impl Executor
│       │   └── describe.rs       # Query description for compile-time checking
│       ├── transaction.rs        # LibSqlTransactionManager
│       ├── options/
│       │   ├── mod.rs            # LibSqlConnectOptions
│       │   ├── connect.rs        # impl ConnectOptions
│       │   └── parse.rs          # URL parsing (libsql:// scheme)
│       ├── row.rs                # LibSqlRow
│       ├── column.rs             # LibSqlColumn
│       ├── value.rs              # LibSqlValue, LibSqlValueRef
│       ├── type_info.rs          # LibSqlTypeInfo
│       ├── arguments.rs          # LibSqlArguments, LibSqlArgumentValue
│       ├── statement.rs          # LibSqlStatement
│       ├── query_result.rs       # LibSqlQueryResult
│       ├── error.rs              # LibSqlError (impl DatabaseError)
│       ├── type_checking.rs      # impl_type_checking! invocation
│       └── types/
│           ├── mod.rs
│           ├── bool.rs
│           ├── int.rs            # i8, i16, i32, i64, u8, u16, u32
│           ├── float.rs          # f32, f64
│           ├── str.rs            # &str, String
│           └── bytes.rs          # &[u8], Vec<u8>
├── libsql-sqlx/                  # Public-facing re-export crate
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs                # Re-exports, type aliases, macro invocations
└── libsql-sqlx-macros/           # (Future) Compile-time proc macros if needed
```

## Key Dependencies

- **`sqlx-core` 0.8.x** — provides all the traits we implement
- **`libsql` 0.9.x** — the libSQL Rust client (all connection modes)
- **`tokio`** — async runtime (already a transitive dep of `libsql`)
- **`futures-core`**, **`futures-util`** — for `Stream` implementations
- **`url`** — for URL parsing in `ConnectOptions`
- **`serde`** (optional, for offline compile-time checking)

## Implementation Phases

### Phase 1: Foundation (Core types & marker type)

1. Set up workspace `Cargo.toml` with `libsql-sqlx-core` and `libsql-sqlx` members
2. Implement `struct LibSql;` with the `Database` trait (all 11 associated types + constants)
3. Implement `LibSqlTypeInfo` — custom type info enum mapping libSQL's 5 types (Null, Integer, Real, Text, Blob) with potential for extension (e.g., DateTime affinity, Boolean affinity, JSON)
4. Implement `LibSqlColumn` — column name, ordinal, type info
5. Implement `LibSqlQueryResult` — changes count + last_insert_rowid, with `Extend` impl
6. Implement `LibSqlError` wrapping `libsql::Error` with `DatabaseError` trait

### Phase 2: Values & Arguments

7. Implement `LibSqlValue` (owned) wrapping `libsql::Value` with `Value` trait
8. Implement `LibSqlValueRef<'r>` — borrowed reference to a value, with `ValueRef` trait
9. Implement `LibSqlRow` wrapping `libsql::Row` with the `Row` trait + `ColumnIndex` for `&str` and `usize`
10. Implement `LibSqlArgumentValue<'q>` enum (Null, Integer, Real, Text, Blob) and `LibSqlArguments<'q>` with the `Arguments` trait
11. Implement `LibSqlStatement<'q>` with the `Statement` trait

### Phase 3: Type Mappings (Custom)

12. Implement `Type<LibSql>` + `Encode<'q, LibSql>` + `Decode<'r, LibSql>` for:
    - `bool` -> Integer (0/1)
    - `i8`, `i16`, `i32`, `i64` -> Integer
    - `u8`, `u16`, `u32` -> Integer
    - `f32`, `f64` -> Real
    - `&str`, `String` -> Text
    - `&[u8]`, `Vec<u8>` -> Blob
    - `Option<T>` via `impl_encode_for_option!`

### Phase 4: Connection & Execution

13. Implement `LibSqlConnectOptions` with URL parsing for `libsql://` scheme:
    - `libsql://:memory:` -> local in-memory
    - `libsql:///path/to/file.db` -> local file
    - `libsql://hostname/dbname?authToken=...` -> remote
    - `libsql://hostname/dbname?authToken=...&localReplica=/path` -> embedded replica
14. Implement `ConnectOptions` trait (`from_url`, `connect`, log settings)
15. Implement `LibSqlConnection` wrapping `libsql::Connection` (+ `libsql::Database` handle)
    - The libsql crate is already async/tokio-native, so no worker thread needed
    - Connection holds: `libsql::Connection`, statement cache, log settings
16. Implement `Connection` trait: `close()`, `ping()`, `begin()`, `flush()`, `shrink_buffers()`
17. Implement `Executor` trait for `&mut LibSqlConnection`:
    - `fetch_many()` — execute query, stream rows as `Either<QueryResult, Row>`
    - `fetch_optional()` — execute query, return first row or None
    - `prepare_with()` — prepare statement, return metadata
    - `describe()` — describe query (parameter count + column info)
18. Implement `LibSqlTransactionManager` — maps to `libsql::Transaction` (BEGIN/COMMIT/ROLLBACK)

### Phase 5: Compile-Time Query Checking

19. Implement `describe()` properly:
    - For local mode: can use the connection directly
    - For remote mode: needs to communicate with the server
    - Return `Describe<LibSql>` with columns, parameter count, nullability
20. Implement `describe_blocking()` as a pub function for the proc macro
21. Implement `TypeChecking` trait via `impl_type_checking!` macro with `ParamChecking::Weak`
22. Add `serde` feature flag for offline mode support

### Phase 6: Re-export Crate & Macro Invocations

23. Set up `libsql-sqlx/src/lib.rs`:
    - Re-export all public types from `libsql-sqlx-core`
    - Invoke macros: `impl_into_arguments_for_arguments!`, `impl_column_index_for_row!`, `impl_column_index_for_statement!`, `impl_acquire!`, `impl_encode_for_option!`
    - Define type aliases: `LibSqlPool`, `LibSqlPoolOptions`, `LibSqlTransaction`
    - Define convenience trait: `LibSqlExecutor`

## Key Design Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Worker thread? | No | Unlike sqlx-sqlite (synchronous C API), `libsql` crate is async-native with tokio. |
| Statement cache? | Yes (`HasStatementCache`) | The libsql crate supports prepared statements. Cache client-side. |
| ParamChecking | Weak | libSQL inherits SQLite's dynamic type system. |
| URL scheme | `libsql://` | Matches Turso's native URL scheme. Mode determined by URL structure. |
| Feature flags | `local`, `remote`, `replica`, `serde` | Control which libsql features are pulled in. |
| Custom types | Beyond SQLite's 5 types | Type affinities (BOOLEAN, DATETIME, JSON) at TypeInfo level. |

## Status: Phases 1-6 Complete

Phases 1 through 6 are fully implemented and passing all 13 integration tests:
- Connection (memory, URL, pool)
- CRUD operations with parameterized queries
- Type encoding/decoding (bool, integers, floats, text, blobs)
- Transactions (commit + rollback)
- Query description and prepared statements
- `fetch_optional` returning `None`

---

## Remaining Work: Phases 7-19

### Phase 7: Improve Error Classification

**Goal**: Replace string-matching error classification with proper SQLite error code mapping.

**Changes to `error.rs`**:

1. **Restructure `LibSqlError`** to extract the numeric error code from
   `libsql::Error::SqliteFailure(c_int, String)` and
   `libsql::Error::RemoteSqliteFailure(i32, i32, String)` variants
2. **Map SQLite extended error codes** to `ErrorKind`:
   - `SQLITE_CONSTRAINT_UNIQUE` (2067) -> `UniqueViolation`
   - `SQLITE_CONSTRAINT_FOREIGNKEY` (787) -> `ForeignKeyViolation`
   - `SQLITE_CONSTRAINT_NOTNULL` (1299) -> `NotNullViolation`
   - `SQLITE_CONSTRAINT_CHECK` (275) -> `CheckViolation`
   - Everything else -> `Other`
3. **Expose the error code** via `DatabaseError::code()` returning the numeric
   SQLite error code as a string
4. **Handle `RemoteSqliteFailure`** which gives both primary and extended error
   codes — use the extended code for classification

**Files**: `libsql-sqlx-core/src/error.rs`

**Tests**: Add tests for each `ErrorKind` by triggering real constraint violations
(UNIQUE, FK, NOT NULL, CHECK) in the integration tests.

---

### Phase 8: Enhance `LibSqlDataType` for Richer Type Affinities

**Goal**: Add dedicated type affinity variants so compile-time type checking and
optional type features work correctly.

**Changes to `type_info.rs`**:

1. **Expand `LibSqlDataType`** — replace the current 5+1 variants with:
   ```
   Null, Integer, Real, Text, Blob, Bool, Int4, Date, Time, Datetime
   ```
   Remove `DeclaredType(String)` — it complicates serde and isn't needed if we
   map all standard SQLite declared types
2. **Update `from_declared_type()`** to return the new specific variants:
   - `"BOOLEAN"` / `"BOOL"` -> `Bool`
   - `"INT4"` -> `Int4`
   - `"DATE"` -> `Date`
   - `"TIME"` -> `Time`
   - `"DATETIME"` / `"TIMESTAMP"` -> `Datetime`
3. **Update `TypeInfo::name()`** for the new variants
4. **Update `type_compatible()`** — `Bool`/`Int4` are compatible with `Integer`;
   `Date`/`Time`/`Datetime` are compatible with `Text`
5. **Update existing type impls** — `bool` should return `Bool` as its
   `type_info()`, not `Integer`

**Ripple effects**: The `type_checking.rs` invocation and existing `Type<LibSql>`
impls need updating to use the new variant names.

**Files**: `type_info.rs`, `types/bool.rs`, `type_checking.rs`

---

### Phase 9: Offline Mode (Serde Support)

**Goal**: Enable `sqlx prepare` / offline compile-time checking by making types
serializable.

**Changes**:

1. **Add `serde` as optional dependency** to `libsql-sqlx-core/Cargo.toml`
2. **Add `offline` feature flag**: `offline = ["sqlx-core/offline", "dep:serde"]`
3. **Derive `Serialize`/`Deserialize`** (behind
   `#[cfg_attr(feature = "offline", ...)]`) on:
   - `LibSqlDataType`
   - `LibSqlTypeInfo`
   - `LibSqlColumn`
4. **Forward the `offline` feature** from `libsql-sqlx` to `libsql-sqlx-core`

**Files**: Both `Cargo.toml`s, `type_info.rs`, `column.rs`

---

### Phase 10: Optional Type Features — `chrono`

**Goal**: Support `chrono` date/time types as query parameters and results.

**New file**: `libsql-sqlx-core/src/types/chrono.rs`

**Types to implement** (`Type + Encode + Decode`):

| Rust Type | Type Affinity | Storage Format |
|-----------|--------------|----------------|
| `chrono::NaiveDate` | `Date` | TEXT (`YYYY-MM-DD`) |
| `chrono::NaiveTime` | `Time` | TEXT (`HH:MM:SS.fff`) |
| `chrono::NaiveDateTime` | `Datetime` | TEXT (`YYYY-MM-DD HH:MM:SS.fff`) |
| `chrono::DateTime<Utc>` | `Datetime` | TEXT (RFC 3339) |
| `chrono::DateTime<Local>` | `Datetime` | TEXT (RFC 3339) |
| `chrono::DateTime<FixedOffset>` | `Datetime` | TEXT (RFC 3339) |

**Decode flexibility** (following sqlx-sqlite's pattern):
- TEXT: Try multiple format patterns (RFC 3339, space-separated, T-separated,
  with/without timezone, with/without fractional seconds)
- INTEGER: Unix epoch seconds
- REAL: Julian day number

**Cargo.toml changes**:
- `chrono = { version = "0.4", features = ["std", "clock"], optional = true }`
- Feature: `chrono = ["dep:chrono", "sqlx-core/chrono"]`

**Also update**: `types/mod.rs`, `type_checking.rs` (add chrono types to the macro)

---

### Phase 11: Optional Type Features — `time`

**Goal**: Support `time` crate date/time types.

**New file**: `libsql-sqlx-core/src/types/time.rs`

**Types to implement**:

| Rust Type | Type Affinity | Storage Format |
|-----------|--------------|----------------|
| `time::Date` | `Date` | TEXT (`YYYY-MM-DD`) |
| `time::Time` | `Time` | TEXT (`HH:MM:SS.subsec`) |
| `time::PrimitiveDateTime` | `Datetime` | TEXT (`YYYY-MM-DD HH:MM:SS.subsec`) |
| `time::OffsetDateTime` | `Datetime` | TEXT (RFC 3339) |

**Decode flexibility**: TEXT and INTEGER (unix epoch). No REAL/Julian day support
(matching sqlx-sqlite).

**Cargo.toml changes**:
- `time = { version = "0.3", features = ["formatting", "parsing", "macros"], optional = true }`
- Feature: `time = ["dep:time", "sqlx-core/time"]`

**Note**: When both `chrono` and `time` are enabled, `time` should take precedence
in `type_checking.rs` (matching sqlx-sqlite behavior with
`#[cfg(all(feature = "chrono", not(feature = "time")))]`).

---

### Phase 12: Optional Type Features — `uuid`

**Goal**: Support `uuid::Uuid` type.

**New file**: `libsql-sqlx-core/src/types/uuid.rs`

**Types to implement**:

| Rust Type | Type Affinity | Storage Format |
|-----------|--------------|----------------|
| `uuid::Uuid` | `Blob` | BLOB (16-byte raw) |
| `uuid::fmt::Hyphenated` | `Text` | TEXT (hyphenated string) |
| `uuid::fmt::Simple` | `Text` | TEXT (simple string, no hyphens) |

**Cargo.toml changes**:
- `uuid = { version = "1", optional = true }`
- Feature: `uuid = ["dep:uuid", "sqlx-core/uuid"]`

---

### Phase 13: Optional Type Features — `json`

**Goal**: Support `sqlx::types::Json<T>` for arbitrary serializable types.

**New file**: `libsql-sqlx-core/src/types/json.rs`

**Types to implement**:
- `sqlx_core::types::Json<T>` where `T: Serialize` -> `Text` affinity, stored as
  JSON text

**Implementation**: Delegates to `Json::encode_to_string()` /
`Json::decode_from_string()` from sqlx-core.

**Cargo.toml changes**:
- Feature: `json = ["sqlx-core/json", "dep:serde"]`
- Requires `serde` as a dependency (already optional from Phase 9)

---

### Phase 14: `Text<T>` Type Adapter

**Goal**: Support `sqlx_core::types::Text<T>` for wrapping Display/FromStr types
as TEXT.

**New file**: `libsql-sqlx-core/src/types/text.rs`

**Implementation**:
- `Type<LibSql> for Text<T>` -> `Text` affinity
- `Encode` delegates to `T::fmt()` (Display) -> TEXT
- `Decode` delegates to `T::from_str()` (FromStr) -> TEXT

**No feature gate** — always compiled (matches sqlx-sqlite).

---

### Phase 15: Update `type_checking.rs`

**Goal**: Register all new types with the compile-time type checking macro.

**Changes to `type_checking.rs`**:

```rust
impl_type_checking!(
    LibSql {
        bool,
        i8, i16, i32, i64,
        u8, u16, u32,
        f32, f64,
        String,
        Vec<u8>,

        #[cfg(all(feature = "chrono", not(feature = "time")))]
        sqlx::types::chrono::NaiveDate,
        #[cfg(all(feature = "chrono", not(feature = "time")))]
        sqlx::types::chrono::NaiveDateTime,
        #[cfg(all(feature = "chrono", not(feature = "time")))]
        sqlx::types::chrono::DateTime<sqlx::types::chrono::Utc>
            | sqlx::types::chrono::DateTime<_>,

        #[cfg(feature = "time")]
        sqlx::types::time::OffsetDateTime,
        #[cfg(feature = "time")]
        sqlx::types::time::PrimitiveDateTime,
        #[cfg(feature = "time")]
        sqlx::types::time::Date,

        #[cfg(feature = "uuid")]
        sqlx::types::Uuid,
    },
    ParamChecking::Weak,
    feature-types: _info => None,
);
```

---

### Phase 16: Migration Support

**Goal**: Implement `MigrateDatabase` and `Migrate` traits so `sqlx migrate run`
works.

**New file**: `libsql-sqlx-core/src/migrate.rs`

**Feature gate**: `migrate` feature in Cargo.toml: `migrate = ["sqlx-core/migrate"]`

#### `impl MigrateDatabase for LibSql`

| Method | Implementation |
|--------|---------------|
| `create_database(url)` | Parse options, build database (creates file on disk). For in-memory, no-op. |
| `database_exists(url)` | Parse options. For local: check if file exists. For in-memory: always true. For remote: attempt connection + ping. |
| `drop_database(url)` | Parse options. For local: `tokio::fs::remove_file()`. For in-memory: no-op. For remote: error (can't drop remote via SQLx). |

#### `impl Migrate for LibSqlConnection`

| Method | Implementation |
|--------|---------------|
| `ensure_migrations_table()` | Execute `CREATE TABLE IF NOT EXISTS _sqlx_migrations (...)` |
| `dirty_version()` | `SELECT version FROM _sqlx_migrations WHERE success = false ORDER BY version LIMIT 1` |
| `list_applied_migrations()` | `SELECT version, checksum FROM _sqlx_migrations ORDER BY version` |
| `lock()` / `unlock()` | No-op (same as SQLite — file-level locking is sufficient) |
| `apply(migration)` | Begin tx -> execute SQL -> INSERT into `_sqlx_migrations` -> commit -> update `execution_time` |
| `revert(migration)` | Begin tx -> execute revert SQL -> DELETE from `_sqlx_migrations` -> commit |

**`_sqlx_migrations` table schema**:

```sql
CREATE TABLE IF NOT EXISTS _sqlx_migrations (
    version      BIGINT  PRIMARY KEY,
    description  TEXT    NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success      BOOLEAN NOT NULL,
    checksum     BLOB    NOT NULL,
    execution_time BIGINT NOT NULL
);
```

---

### Phase 17: `Any` Driver Integration

**Goal**: Allow `libsql-sqlx` to participate in SQLx's runtime-polymorphic `Any`
driver system.

**New file**: `libsql-sqlx-core/src/any.rs`

**Feature gate**: `any` feature in Cargo.toml: `any = ["sqlx-core/any"]`

**Required implementations**:

1. **`declare_driver_with_optional_migrate!(DRIVER = LibSql);`** — creates the
   `pub const DRIVER: AnyDriver`

2. **`impl AnyConnectionBackend for LibSqlConnection`** — delegates all methods:
   - `name()` -> `"libSQL"`
   - `close/ping/begin/commit/rollback/start_rollback` -> delegate to
     Connection/TransactionManager
   - `get_transaction_depth()` -> `self.transaction_depth`
   - `fetch_many/fetch_optional` -> convert `AnyArguments` to `LibSqlArguments`,
     execute, convert results to `AnyRow`/`AnyQueryResult`
   - `prepare_with/describe` -> delegate and convert types
   - `as_migrate()` -> return `self` (behind `#[cfg(feature = "migrate")]`)

3. **Type conversions** (`TryFrom` impls):
   - `TryFrom<&LibSqlTypeInfo> for AnyTypeInfo` — map `Integer->BigInt`,
     `Real->Double`, `Text->Text`, `Blob->Blob`, `Null->Null`, `Bool->Bool`,
     `Int4->Integer`, etc.
   - `TryFrom<&LibSqlColumn> for AnyColumn`
   - `TryFrom<&LibSqlRow> for AnyRow` — use `AnyRow::map_from()`
   - `TryFrom<&AnyConnectOptions> for LibSqlConnectOptions`

4. **Helper functions**:
   - `map_arguments(AnyArguments) -> LibSqlArguments`
   - `map_result(LibSqlQueryResult) -> AnyQueryResult`

**User-facing API**: Users register the driver with:
```rust
sqlx_core::any::install_drivers(&[libsql_sqlx_core::any::DRIVER]);
```

---

### Phase 18: Tests for All New Features

**New test files** (in `libsql-sqlx/tests/`):

| File | Phase | Feature Gate |
|------|-------|-------------|
| `error_classification.rs` | 7 | (none) |
| `types_chrono.rs` | 10 | `chrono` |
| `types_time.rs` | 11 | `time` |
| `types_uuid.rs` | 12 | `uuid` |
| `types_json.rs` | 13 | `json` |
| `migrate.rs` | 16 | `migrate` |
| `any.rs` | 17 | `any` |

---

### Phase 19: Feature Flag Propagation in `libsql-sqlx`

**Changes to `libsql-sqlx/Cargo.toml`**:

```toml
[features]
chrono  = ["libsql-sqlx-core/chrono"]
time    = ["libsql-sqlx-core/time"]
uuid    = ["libsql-sqlx-core/uuid"]
json    = ["libsql-sqlx-core/json"]
offline = ["libsql-sqlx-core/offline"]
migrate = ["libsql-sqlx-core/migrate"]
any     = ["libsql-sqlx-core/any"]
```

---

## New Files Summary (Phases 7-19)

| File | Phase | Feature Gate |
|------|-------|-------------|
| `types/text.rs` | 14 | (none) |
| `types/chrono.rs` | 10 | `chrono` |
| `types/time.rs` | 11 | `time` |
| `types/uuid.rs` | 12 | `uuid` |
| `types/json.rs` | 13 | `json` |
| `migrate.rs` | 16 | `migrate` |
| `any.rs` | 17 | `any` |
| `tests/error_classification.rs` | 18 | (none) |
| `tests/types_chrono.rs` | 18 | `chrono` |
| `tests/types_time.rs` | 18 | `time` |
| `tests/types_uuid.rs` | 18 | `uuid` |
| `tests/types_json.rs` | 18 | `json` |
| `tests/migrate.rs` | 18 | `migrate` |
| `tests/any.rs` | 18 | `any` |

---

## Implementation Order & Dependencies

```
Phase 7  (Error codes)        <- standalone, no dependencies
Phase 8  (DataType expansion) <- standalone, but Phases 10-15 depend on it
Phase 9  (Offline/serde)      <- depends on Phase 8 (no DeclaredType(String))
Phase 14 (Text<T> adapter)    <- standalone
Phase 10 (chrono)             <- depends on Phase 8
Phase 11 (time)               <- depends on Phase 8
Phase 12 (uuid)               <- depends on Phase 8
Phase 13 (json)               <- depends on Phase 9 (serde)
Phase 15 (type_checking)      <- depends on Phases 10-13
Phase 16 (migrations)         <- standalone
Phase 17 (Any driver)         <- depends on all type impls being present
Phase 18 (tests)              <- after each phase
Phase 19 (feature propagation)<- after all features defined
```

**Suggested execution grouping**:

1. **Batch 1 — Foundations**: Phases 7, 8, 9, 14
2. **Batch 2 — Optional types**: Phases 10, 11, 12, 13, 15
3. **Batch 3 — Integrations**: Phases 16, 17
4. **Throughout**: Phase 18 (tests after each batch)
5. **Final**: Phase 19 (feature propagation)

---

## Estimated Effort per Phase

| Phase | Complexity | Notes |
|-------|-----------|-------|
| 7 (errors) | Low | ~50 lines changed |
| 8 (DataType) | Medium | Ripple effects across types/type_checking |
| 9 (offline) | Low | Just derive annotations + feature flags |
| 10 (chrono) | High | 6 types, complex decode with 12+ format patterns |
| 11 (time) | Medium | 4 types, similar to chrono but simpler |
| 12 (uuid) | Low | 3 types, straightforward |
| 13 (json) | Low | Delegates to sqlx-core |
| 14 (Text<T>) | Low | ~30 lines |
| 15 (type_checking) | Low | Update macro invocation |
| 16 (migrations) | Medium | ~150 lines, SQL schema management |
| 17 (Any driver) | High | ~250 lines, many type conversions |
| 18 (tests) | Medium | One test file per feature |
| 19 (feature flags) | Low | Cargo.toml only |

---

## Risks & Open Questions

1. **`describe()` for remote mode**: May need `EXPLAIN`/`PRAGMA table_info` over HTTP.
2. **`describe_blocking()` for proc macros**: Need `tokio::runtime::Runtime::block_on()` wrapper.
3. **Connection pooling**: Ensure `LibSqlConnection` works with sqlx's `Pool<DB>`.
4. **Embedded replica sync**: Need to expose `db.sync()` through the driver API.
5. **`Any` driver registration**: External to sqlx workspace, so users must call
   `install_drivers()` manually or use a helper we provide.
6. **`chrono` vs `time` precedence**: When both features are enabled, `time` takes
   precedence in `type_checking.rs` (matching sqlx-sqlite behavior).
