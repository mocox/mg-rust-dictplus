use std::path::Path;
use rusqlite::{Connection, Error};

/// Gets a database connection
///
/// # Returns
/// * `Result<Connection>` - A Result containing a database connection or an error
pub fn connect_to_db() -> Result<Connection, Error> {
    let db_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/backend/data-sources/dictplus.db");
    Connection::open(db_path)
}
