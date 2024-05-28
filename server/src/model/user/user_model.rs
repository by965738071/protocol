use common::dbconfig::DB;
use ormlite::model::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Model, Clone, Serialize, Deserialize)]
#[ormlite(table = "user")]
pub struct User {
    #[ormlite(primary_key)]
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub user_name: Option<String>,
    pub password: Option<String>,
}

impl User {
    pub async fn login(payload: LoginRequest) -> anyhow::Result<Option<String>> {
        let user = Self::find_by_user_name(payload.user_name.unwrap().as_str()).await?;
        if let Some(u) = user {}
        todo!()
    }

    /**
     * 查询所有用户
     */
    pub async fn find_all() -> anyhow::Result<Vec<User>> {
        let db = DB.get().unwrap();
        let users = User::select().fetch_all(db).await?;
        Ok(users)
    }
    /**
     * 根据user_id 查找用户
     */
    pub async fn find_by_user_id(user_id: i64) -> anyhow::Result<Option<User>> {
        let db = DB.get().unwrap();
        let user = User::select()
            .where_("user_id=?")
            .bind(user_id)
            .fetch_optional(db)
            .await?;
        Ok(user)
    }
    /**
     * 根据user_name 查找用户
     */
    pub async fn find_by_user_name(user_name: &str) -> anyhow::Result<Option<User>> {
        let db = DB.get().unwrap();
        let user = User::select()
            .where_("user_name=?")
            .bind(user_name)
            .fetch_optional(db)
            .await?;
        Ok(user)
    }

    /**
     * 添加用户
     */
    pub async fn add_user(user: User) -> anyhow::Result<User> {
        let db = DB.get().unwrap();
        let result = user.insert(db).await?;
        Ok(result)
    }
}
