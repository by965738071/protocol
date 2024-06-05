use once_cell::sync::{Lazy, OnceCell};

use rbatis::RBatis;


use crate::appconfig::CONFIG;

pub static GLOBAL_DB: Lazy<RBatis> = Lazy::new(RBatis::new);
pub static DB: OnceCell<RBatis> = OnceCell::new();

pub async fn build_pool_orm() -> anyhow::Result<()> {
    let db_path = &CONFIG.database.sqlite.url;
    let rbatis = RBatis::new();
    rbatis
        .link(rbdc_sqlite::driver::SqliteDriver {}, db_path)
        .await?;
    DB.get_or_init(|| rbatis);

    Ok(())
}
