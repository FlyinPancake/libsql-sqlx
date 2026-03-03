use std::fmt::{self, Debug, Display};

/// The underlying data type for a libSQL column or value.
///
/// libSQL shares SQLite's core storage classes (Null, Integer, Real, Text,
/// Blob) but we extend the enum with *affinity* variants so that
/// compile-time type checking can distinguish, e.g., a `BOOLEAN` column
/// from a plain `INTEGER` column.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "offline", derive(serde::Serialize, serde::Deserialize))]
pub enum LibSqlDataType {
    /// SQL NULL.
    Null,
    /// INTEGER storage class.
    Integer,
    /// REAL storage class.
    Real,
    /// TEXT storage class.
    Text,
    /// BLOB storage class.
    Blob,
    /// BOOLEAN affinity — stored as INTEGER (0/1).
    Bool,
    /// INT4 affinity — a 4-byte integer declared type.
    Int4,
    /// DATE affinity — stored as TEXT (YYYY-MM-DD).
    Date,
    /// TIME affinity — stored as TEXT (HH:MM:SS).
    Time,
    /// DATETIME / TIMESTAMP affinity — stored as TEXT (ISO 8601).
    Datetime,
}

impl LibSqlDataType {
    /// Returns the underlying SQLite storage class for this data type.
    pub fn storage_class(&self) -> &'static str {
        match self {
            Self::Null => "NULL",
            Self::Integer | Self::Bool | Self::Int4 => "INTEGER",
            Self::Real => "REAL",
            Self::Text | Self::Date | Self::Time | Self::Datetime => "TEXT",
            Self::Blob => "BLOB",
        }
    }
}

/// Type information for a libSQL value.
///
/// Wraps [`LibSqlDataType`] and provides the [`sqlx_core::type_info::TypeInfo`]
/// trait implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "offline", derive(serde::Serialize, serde::Deserialize))]
pub struct LibSqlTypeInfo(pub(crate) LibSqlDataType);

impl LibSqlTypeInfo {
    pub fn new(data_type: LibSqlDataType) -> Self {
        Self(data_type)
    }

    pub fn data_type(&self) -> &LibSqlDataType {
        &self.0
    }

    /// Parse a column declared type string (e.g., "INTEGER", "TEXT", "BOOLEAN",
    /// "DATETIME") into a [`LibSqlTypeInfo`].
    pub fn from_declared_type(declared: &str) -> Self {
        let upper = declared.trim().to_uppercase();
        let data_type = match upper.as_str() {
            // BOOLEAN affinity
            "BOOLEAN" | "BOOL" => LibSqlDataType::Bool,

            // INT4 affinity
            "INT4" => LibSqlDataType::Int4,

            // DATE affinity
            "DATE" => LibSqlDataType::Date,

            // TIME affinity (not DATETIME/TIMESTAMP — those are below)
            "TIME" => LibSqlDataType::Time,

            // DATETIME / TIMESTAMP affinity
            "DATETIME" | "TIMESTAMP" => LibSqlDataType::Datetime,

            // INTEGER affinity
            "INT" | "INTEGER" | "TINYINT" | "SMALLINT" | "MEDIUMINT" | "BIGINT"
            | "UNSIGNED BIG INT" | "INT2" | "INT8" => LibSqlDataType::Integer,

            // REAL affinity
            "REAL" | "DOUBLE" | "DOUBLE PRECISION" | "FLOAT" => LibSqlDataType::Real,

            // TEXT affinity
            "TEXT" | "CHARACTER" | "VARCHAR" | "VARYING CHARACTER" | "NCHAR"
            | "NATIVE CHARACTER" | "NVARCHAR" | "CLOB" => LibSqlDataType::Text,

            // BLOB affinity
            "BLOB" => LibSqlDataType::Blob,

            // NULL
            "NULL" => LibSqlDataType::Null,

            // Fallback: apply SQLite type affinity rules based on substrings.
            _ => {
                if upper.contains("INT") {
                    LibSqlDataType::Integer
                } else if upper.contains("CHAR") || upper.contains("CLOB") || upper.contains("TEXT")
                {
                    LibSqlDataType::Text
                } else if upper.contains("BLOB") || upper.is_empty() {
                    LibSqlDataType::Blob
                } else if upper.contains("REAL") || upper.contains("FLOA") || upper.contains("DOUB")
                {
                    LibSqlDataType::Real
                } else {
                    // SQLite numeric affinity fallback
                    LibSqlDataType::Integer
                }
            }
        };
        Self(data_type)
    }
}

impl Display for LibSqlTypeInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(<Self as sqlx_core::type_info::TypeInfo>::name(self))
    }
}

impl sqlx_core::type_info::TypeInfo for LibSqlTypeInfo {
    fn is_null(&self) -> bool {
        matches!(self.0, LibSqlDataType::Null)
    }

    fn name(&self) -> &str {
        match &self.0 {
            LibSqlDataType::Null => "NULL",
            LibSqlDataType::Integer => "INTEGER",
            LibSqlDataType::Real => "REAL",
            LibSqlDataType::Text => "TEXT",
            LibSqlDataType::Blob => "BLOB",
            LibSqlDataType::Bool => "BOOLEAN",
            LibSqlDataType::Int4 => "INT4",
            LibSqlDataType::Date => "DATE",
            LibSqlDataType::Time => "TIME",
            LibSqlDataType::Datetime => "DATETIME",
        }
    }

    fn type_compatible(&self, other: &Self) -> bool {
        if self == other {
            return true;
        }
        if self.is_null() || other.is_null() {
            return true;
        }
        // Types that share the same storage class are compatible.
        // This is important for SQLite's flexible type system.
        match (&self.0, &other.0) {
            // Integer family: Integer, Bool, Int4
            (
                LibSqlDataType::Integer | LibSqlDataType::Bool | LibSqlDataType::Int4,
                LibSqlDataType::Integer | LibSqlDataType::Bool | LibSqlDataType::Int4,
            ) => true,
            // Text family: Text, Date, Time, Datetime
            (
                LibSqlDataType::Text
                | LibSqlDataType::Date
                | LibSqlDataType::Time
                | LibSqlDataType::Datetime,
                LibSqlDataType::Text
                | LibSqlDataType::Date
                | LibSqlDataType::Time
                | LibSqlDataType::Datetime,
            ) => true,
            _ => false,
        }
    }
}
