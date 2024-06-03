use once_cell::sync::Lazy;

use rbatis::RBatis;
use redis::Client;

use crate::appconfig::CONFIG;

pub static GLOBAL_DB: Lazy<RBatis> = Lazy::new(RBatis::new);

 
pub async fn build_pool_orm() -> anyhow::Result<()> {
    let db_path = &CONFIG.database.sqlite.url;
    GLOBAL_DB
        .link(rbdc_sqlite::driver::SqliteDriver {}, db_path)
        .await?;
    Ok(())
}

 