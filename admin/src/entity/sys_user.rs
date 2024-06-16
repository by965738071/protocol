#![allow(clippy::too_many_arguments)]

use sqlx::{Execute, Executor, FromRow, Sqlite};

use crate::entity::{Page, PaginationOptions};
use crate::SQLX;
use crate::vo::sys_user_vo::SysUserPageReqVo;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, FromRow)]
pub struct SysUser {
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub admin: Option<i64>,
    pub remark: Option<String>,
    pub state: Option<i32>,
    pub create_time: Option<String>,
    pub org_id: Option<i64>,
}

impl SysUser {
    pub async fn query_user(user_name: Option<String>, org_id: Option<i64>) -> anyhow::Result<Option<SysUser>> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;
        let user = sqlx::query_as::<_, SysUser>("select * from sys_user where user_name = ? and org_id = ?")
            .bind(user_name)
            .bind(org_id)
            .fetch_optional(db).await?;
        Ok(user)
    }
    pub async fn query_page(org_id: i64, payload: SysUserPageReqVo) -> anyhow::Result<Page<SysUser>> {
        let paginate_option = PaginationOptions { page_no: payload.page_no, page_size: payload.page_size };
        let mut builder = sqlx::QueryBuilder::<Sqlite>::new("select * from sys_user where org_id=");
        let builder_query = builder.push_bind(org_id);
        let sql = builder_query.build().sql();
        println!("{}", sql);
        let pages = super::query_page::<SysUser>(sql, &paginate_option).await?;
        Ok(pages)
    }
}