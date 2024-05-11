use core::panic;

use once_cell::sync::{Lazy, OnceCell};
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use welds::Client;

use crate::appconfig::CONFIG;

//pub static SQLITE_POOL: OnceCell<Pool<SqliteConnectionManager>> = OnceCell::new();

pub static SQLITE: Lazy<Pool<SqliteConnectionManager>> = Lazy::new(build_sqlite_pool);

pub static ORM_SQLITE: OnceCell<Box<dyn welds::Client>> = OnceCell::new();

pub fn build_sqlite_pool() -> Pool<SqliteConnectionManager> {
    let url = &CONFIG.database.sqlite.url;

    let manager = SqliteConnectionManager::file(url);
    Pool::builder().build(manager).unwrap()

    // SQLITE_POOL.get_or_init(|| pool.clone());
}

pub async fn build_sqlite_orm() -> anyhow::Result<Box<dyn Client>> {
    let url = &CONFIG.database.sqlite.url;
    let client = welds::connections::connect(url).await?;
    Ok(client)
}
