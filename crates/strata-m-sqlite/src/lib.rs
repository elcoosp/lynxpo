//! `strata-m-sqlite` — the portable core for the `sqlite` module.
//!
//! The core owns database open/exec/query semantics and row decoding. Native
//! shims only resolve the on-device database path and forward the results.
//!
//! The module spec (`spec/sqlite.spec.ts`) maps:
//! - `openDatabase(name)` → [`Database::open`],
//! - `execSync(query)` → [`Database::exec`],
//! - `getAllSync(query)` → [`Database::query`].
//!
//! No panics: every failure is a typed [`Error`].

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::path::Path;

use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};

/// A decoded SQLite value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

/// One result row: column name plus decoded value.
pub type Row = Vec<(String, Value)>;

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// The database could not be opened.
    Open(String),
    /// A statement failed to execute.
    Exec(String),
    /// A query failed to prepare or read.
    Query(String),
    /// The statement did not produce rows.
    NoRows,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Open(message) => write!(f, "sqlite: open failed: {message}"),
            Self::Exec(message) => write!(f, "sqlite: exec failed: {message}"),
            Self::Query(message) => write!(f, "sqlite: query failed: {message}"),
            Self::NoRows => f.write_str("sqlite: statement did not return rows"),
        }
    }
}

impl std::error::Error for Error {}

/// A live SQLite connection.
pub struct Database {
    connection: Connection,
}

impl Database {
    /// Open a database by path, or `:memory:` for an in-memory database.
    ///
    /// The file format is SQLite 3; the bundled engine is pinned by the
    /// workspace `rusqlite` version so page formats stay compatible with the
    /// legacy native implementation.
    ///
    /// # Errors
    /// Returns [`Error::Open`] if the file cannot be opened.
    pub fn open(name: &str) -> Result<Self, Error> {
        let connection = if name == ":memory:" {
            Connection::open_in_memory()
        } else {
            Connection::open_with_flags(
                Path::new(name),
                OpenFlags::SQLITE_OPEN_READ_WRITE
                    | OpenFlags::SQLITE_OPEN_CREATE
                    | OpenFlags::SQLITE_OPEN_URI,
            )
        }
        .map_err(|error| Error::Open(error.to_string()))?;
        Ok(Self { connection })
    }

    /// Execute a statement. Statements with result columns return decoded rows;
    /// statements without result columns return an empty vector.
    ///
    /// # Errors
    /// Returns [`Error::Exec`] or [`Error::Query`] on failure.
    pub fn exec(&self, query: &str) -> Result<Vec<Row>, Error> {
        let mut statement = self
            .connection
            .prepare(query)
            .map_err(|error| Error::Exec(error.to_string()))?;
        if statement.column_count() == 0 {
            statement
                .execute([])
                .map_err(|error| Error::Exec(error.to_string()))?;
            return Ok(Vec::new());
        }
        self.collect_rows(&mut statement)
    }

    /// Run a query and decode every row.
    ///
    /// # Errors
    /// Returns [`Error::NoRows`] when `query` has no result columns, or
    /// [`Error::Query`] when preparation/reading fails.
    pub fn query(&self, query: &str) -> Result<Vec<Row>, Error> {
        let mut statement = self
            .connection
            .prepare(query)
            .map_err(|error| Error::Query(error.to_string()))?;
        if statement.column_count() == 0 {
            return Err(Error::NoRows);
        }
        self.collect_rows(&mut statement)
    }

    fn collect_rows(&self, statement: &mut rusqlite::Statement<'_>) -> Result<Vec<Row>, Error> {
        let columns = statement.column_count();
        let names: Vec<String> = (0..columns)
            .map(|index| {
                statement
                    .column_name(index)
                    .map_or_else(|_| index.to_string(), ToString::to_string)
            })
            .collect();
        let mut rows = statement
            .query([])
            .map_err(|error| Error::Query(error.to_string()))?;
        let mut output = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| Error::Query(error.to_string()))?
        {
            let mut decoded = Vec::with_capacity(columns);
            for (index, name) in names.iter().enumerate() {
                let value = row
                    .get_ref(index)
                    .map_err(|error| Error::Query(error.to_string()))?;
                decoded.push((name.clone(), decode(value)));
            }
            output.push(decoded);
        }
        Ok(output)
    }
}

fn decode(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(value) => Value::Integer(value),
        ValueRef::Real(value) => Value::Real(value),
        ValueRef::Text(value) => Value::Text(String::from_utf8_lossy(value).into_owned()),
        ValueRef::Blob(value) => Value::Blob(value.to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_round_trip() {
        let db = Database::open(":memory:").unwrap();
        db.exec("CREATE TABLE kv (id INTEGER PRIMARY KEY, value TEXT)")
            .unwrap();
        assert!(
            db.exec("INSERT INTO kv (id, value) VALUES (1, 'lynxpo')")
                .unwrap()
                .is_empty()
        );
        let rows = db.query("SELECT id, value FROM kv").unwrap();
        assert_eq!(
            rows,
            vec![vec![
                ("id".to_string(), Value::Integer(1)),
                ("value".to_string(), Value::Text("lynxpo".to_string())),
            ]]
        );
    }

    #[test]
    fn file_round_trip_and_page_format() {
        let dir = std::env::temp_dir().join(format!("strata-sqlite-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("strata.sqlite");
        let path = path.to_str().unwrap();

        {
            let db = Database::open(path).unwrap();
            db.exec("PRAGMA page_size = 4096").unwrap();
            db.exec("CREATE TABLE kv (id INTEGER PRIMARY KEY, value TEXT)")
                .unwrap();
            db.exec("INSERT INTO kv (id, value) VALUES (1, 'persisted')")
                .unwrap();
        }

        let bytes = std::fs::read(path).unwrap();
        assert!(bytes.starts_with(b"SQLite format 3\0"));

        let db = Database::open(path).unwrap();
        let rows = db.query("SELECT value FROM kv WHERE id = 1").unwrap();
        assert_eq!(
            rows,
            vec![vec![(
                "value".to_string(),
                Value::Text("persisted".to_string()),
            )]]
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn query_without_columns_is_typed() {
        let db = Database::open(":memory:").unwrap();
        assert!(matches!(
            db.query("CREATE TABLE kv (id INTEGER)"),
            Err(Error::NoRows)
        ));
    }
}
