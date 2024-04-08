use std::time::Duration;

use once_cell::sync::Lazy;
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

use crate::appconfig::CONFIG;

//pub static SQLITE_POOL: OnceCell<Pool<SqliteConnectionManager>> = OnceCell::new();

pub static SQLITE: Lazy<Pool<SqliteConnectionManager>> = Lazy::new(build_sqlite_pool);

pub fn build_sqlite_pool() -> Pool<SqliteConnectionManager> {
    let url = &CONFIG.database.sqlite.url;

    let manager = SqliteConnectionManager::file(url);

    r2d2::Pool::builder()
    .max_size(15)
    .connection_timeout(Duration::from_secs(2))
    .build(manager).unwrap()

    // SQLITE_POOL.get_or_init(|| pool.clone());
}
