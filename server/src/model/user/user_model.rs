use axum::extract::Request;
use axum::Extension;
use chrono::{Local, NaiveDateTime};
use common::appconfig::CONFIG;
use common::dbconfig::DB;
use jsonwebtoken::{EncodingKey, Header};

use ormlite::{model::*, query, sqlite::Sqlite};

use serde::{Deserialize, Serialize};
use winapi::um::winnt::PAGE_GUARD;

use crate::http::middle::Claims;
use crate::model::user_role::user_role_model::UserRole;
use crate::model::Paginate;

#[derive(Debug, Model, Clone, Serialize, Deserialize, Default)]
#[ormlite(table = "user")]
pub struct User {
    #[ormlite(primary_key)]
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub real_name: Option<String>,
    pub phone: Option<String>,
    pub super_admin: Option<u8>,
    pub remark: Option<String>,
    pub create_time: Option<NaiveDateTime>,
    pub org_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub user_name: Option<String>,
    pub password: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddUserRolesRequest {
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub real_name: Option<String>,
    pub phone: Option<String>,
    pub super_admin: Option<u8>,
    pub remark: Option<String>,
    pub roles: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteUserRequest {
    pub user_id: Option<i64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchUserPageRequest {
    pub user_name: Option<String>,
    pub real_name: Option<String>,
    pub last_id: Option<i64>,
}

impl User {
    ///用户登录
    pub async fn login(payload: LoginRequest) -> anyhow::Result<String> {
        if payload.user_name.is_none() || payload.password.is_none() {
            anyhow::bail!("user or password error")
        }

        let user = Self::find_by_user_name(payload.user_name.unwrap().as_str()).await?;
        if let Some(u) = user {
            if u.password.eq(&payload.password) {
                //get current time
                let timstamp = Local::now().timestamp();
                let token_config = &CONFIG.server.token;
                let exipre = token_config.expire * 60 + timstamp;
                let claims = Claims {
                    user: u,
                    roles: None,
                    exp: Some(exipre as usize),
                };

                let token = jsonwebtoken::encode(
                    &Header::default(),
                    &claims,
                    &EncodingKey::from_secret(token_config.secret.as_bytes()),
                )?;
                return Ok(token);
            }
            anyhow::bail!("user or password error")
        } else {
            anyhow::bail!("user or password error")
        }
    }

    ///查询所有用户
    pub async fn find_all() -> anyhow::Result<Vec<User>> {
        let db = DB.get().unwrap();
        let users = User::select().fetch_all(db).await?;
        Ok(users)
    }

    ///根据user_id 查找用户
    pub async fn find_by_user_id(user_id: i64) -> anyhow::Result<Option<User>> {
        let db = DB.get().unwrap();
        let user = User::select()
            .where_("user_id=?")
            .bind(user_id)
            .fetch_optional(db)
            .await?;
        Ok(user)
    }

    ///根据user_name 查找用户
    pub async fn find_by_user_name(user_name: &str) -> anyhow::Result<Option<User>> {
        let db = DB.get().unwrap();
        let user = User::select()
            .where_("user_name=?")
            .bind(user_name)
            .fetch_optional(db)
            .await?;
        Ok(user)
    }

    /// 添加用户和角色
    pub async fn add_user_roles(
        add_user_roles_requset: AddUserRolesRequest,
        extensions:Extension<Option<Claims>>
    ) -> anyhow::Result<()> {
         
        let db = DB.get().unwrap();
        let mut user =
            serde_json::from_str::<User>(&serde_json::to_string(&add_user_roles_requset)?)?;
             
        user.org_id = cur_user.user.org_id;
        let result = user.insert(db).await?;
        let roles = add_user_roles_requset.roles;
        if let Some(roles) = roles {
            for ele in roles {
                let user_role = UserRole {
                    user_role_id: None,
                    role_id: Some(ele),
                    user_id: result.user_id,
                    org_id: cur_user.user.org_id,
                };
                user_role.insert(db).await?;
            }
        }

        Ok(())
    }

    ///删除用户
    pub async fn delete_user(
        delete_user_request: DeleteUserRequest,
        request: Request,
    ) -> anyhow::Result<i64> {
        //delete roles
        let cur_user = request.extensions().get::<Claims>().unwrap();
        let db = DB.get().unwrap();
        let _result = query("delete from user_role where user_id =? and org_id = ?")
            .bind(delete_user_request.user_id)
            .bind(cur_user.user.org_id)
            .execute(db)
            .await?;

        let del_user = query("delete from user where user_id = ? and org_id = ?")
            .bind(delete_user_request.user_id)
            .bind(cur_user.user.org_id)
            .execute(db)
            .await?;

        Ok(del_user.last_insert_rowid())
    }

    ///分页查询
    pub async fn find_page(
        search_user_page_request: SearchUserPageRequest,
        request: Request,
    ) -> anyhow::Result<Paginate<User>> {
        let cur_user = request.extensions().get::<Claims>().unwrap();
        let mut sqlx_query_builder =
            sqlx::query_builder::QueryBuilder::<Sqlite>::new("SELECT FIELDS FROM user where 1=1 ");
        if search_user_page_request.user_name.is_some() {
            let sql = format!(
                " and user_name like  '%{}%' and org_id = {}",
                search_user_page_request.user_name.clone().unwrap(),
                cur_user.user.org_id.unwrap()
            );
            sqlx_query_builder.push(&sql);
        }
        if search_user_page_request.real_name.is_some() {
            let sql = format!(
                " and real_name like  '%{}%' and org_id = {}",
                search_user_page_request.user_name.clone().unwrap(),
                cur_user.user.org_id.unwrap()
            );

            sqlx_query_builder.push(&sql);
        }

        let db = DB.get().unwrap();
        let total: i64 =
            sqlx::query_scalar(&sqlx_query_builder.sql().replace("FIELDS", "count(*)"))
                .fetch_one(db)
                .await?;

        let mut last_id = search_user_page_request.last_id.unwrap_or(0);
        sqlx_query_builder
            .push("where user_id > ?")
            .push_bind(last_id)
            .push("order by user_id asc limit 10");

        let user_sql = sqlx_query_builder.sql().replace("FIELDS", "*");
        let users = sqlx::query_as::<Sqlite, User>(&user_sql)
            .fetch_all(db)
            .await?;

        let last = users.last();

        if last.is_some() {
            last_id = last.unwrap().user_id.unwrap();
        }
        Ok(Paginate::new(total, last_id, users))
    }
}
