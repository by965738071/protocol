use std::time::Duration;

use once_cell::sync::OnceCell;
use ormlite::{
    sqlite::{Sqlite, SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    ConnectOptions, Pool,
};
use tracing_log::log;

use crate::appconfig::CONFIG;

pub static DB: OnceCell<Pool<Sqlite>> = OnceCell::new();

pub async fn build_pool_orm() -> anyhow::Result<()> {
    let db_path = &CONFIG.database.sqlite.url;
    let connect_options = SqliteConnectOptions::new()
        .log_slow_statements(log::LevelFilter::Debug, Duration::from_secs(2))
        .busy_timeout(Duration::from_secs(5))
        .filename(db_path)
        .journal_mode(SqliteJournalMode::Wal)
        .pragma("synchronous", "off")
        .pragma("key", "abcdefg")
      
        .log_statements(log::LevelFilter::Debug);

    let sqlite_pool = SqlitePoolOptions::new().connect_lazy_with(connect_options);

    DB.get_or_init(|| sqlite_pool);
    Ok(())
}
