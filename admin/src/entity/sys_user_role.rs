use chrono::{DateTime, Local};

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SysUserRole {
    pub user_role_id: Option<i64>,
    pub user_id: Option<i64>,
    pub role_id: Option<i64>,
    pub create_time: Option<DateTime<Local>>,
}
rbatis::crud!(SysUserRole {});

rbatis::impl_select!(SysUserRole{get_user_role(user_id:i64,org_id:i64) ->Option => 
    "`where org_id = #{org_id} and user_id = #{user_id}`"
});