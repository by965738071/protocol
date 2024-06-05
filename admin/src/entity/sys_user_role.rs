use chrono::{DateTime, Local};

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SysUserRole {
    pub user_role_id: Option<i64>,
    pub user_id:Option<i64>,
    pub role_id:Option<i64>,
    pub create_time :Option<DateTime<Local>>
}
rbatis::crud!(SysUserRole{});
