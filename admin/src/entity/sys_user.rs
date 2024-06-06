#![allow(clippy::too_many_arguments)]

use chrono::{DateTime, Local};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SysUser {
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub admin: Option<i64>,
    pub remark: Option<String>,
    pub state: Option<i32>,
    pub create_time: Option<DateTime<Local>>,
    pub org_id: Option<i64>,
}
rbatis::crud!(SysUser {});
rbatis::impl_select_page!(SysUser{select_page(account:Option<String>,name:Option<String>,org_id:i64) =>
    "`where org_id = #{org_id}`
    if name != '':
      ` and name like #{'%'+name+'%'}`
    if account != '':
      ` and account like #{'%'+account+'%'}`
    if !sql.contains('count'):
     ` order by create_time desc`"
});
