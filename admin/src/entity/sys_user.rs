#![allow(clippy::too_many_arguments)]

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
    pub create_time: Option<String>,
    pub org_id: Option<i64>,
}
rbatis::crud!(SysUser {});
rbatis::impl_select_page!(SysUser{select_page(user_name:Option<String>,name:Option<String>,org_id:i64) =>
    "`where org_id = #{org_id}`
    if name != null:
      ` and name like #{'%'+name+'%'}`
    if account != null:
      ` and user_name like #{'%'+user_name+'%'}`
    if !sql.contains('count'):
     ` order by create_time desc`"
});

rbatis::impl_select!(SysUser{query_login_user(user_name:String,org_id:i64) => "
    `where user_name = #{user_name} and org_id = #{org_id}`
"});
