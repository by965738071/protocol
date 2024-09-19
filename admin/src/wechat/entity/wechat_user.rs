use std::ops::BitAnd;

use serde::{Deserialize, Serialize};
use sqlx::sqlite::SqliteQueryResult;

use crate::SQLX;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WechatUser {
    user_id: Option<i64>,
    user_name: Option<String>,
    open_id: Option<String>,
    head_img: Option<String>,
    wxid: Option<String>,
    score: Option<i64>,
    invite_code: Option<String>,
    invite_count: Option<i64>,
    member_start_time: Option<String>,
    member_end_time: Option<String>,
    create_time: Option<String>,
}

impl WechatUser {
    pub async fn insert(self) -> anyhow::Result<SqliteQueryResult> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;

        let sql = r#"INSERT INTO wechat_user(user_name,open_id,head_img,wxid,score,invite_code,
        invite_count,member_start_time,member_end_time,create_time)values(?,?,?,?,?,?,?,?,?,?)"#;

        let result = sqlx::query(sql)
            .bind(self.user_name)
            .bind(self.open_id)
            .bind(self.head_img)
            .bind(self.wxid)
            .bind(self.score)
            .bind(self.invite_code)
            .bind(self.invite_count)
            .bind(self.member_start_time)
            .bind(self.member_end_time)
            .bind(self.create_time)
            .execute(db)
            .await?;
        Ok(result)
    }

    pub async fn edit(self) -> anyhow::Result<SqliteQueryResult> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;

        let sql = r#"UPDATE wechat_user SET"#;
        
        todo!()
    }
}
