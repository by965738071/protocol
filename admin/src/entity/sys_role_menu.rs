use chrono::{DateTime, Local};
use rbatis::crud;

#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SysRoleMenu {
    pub role_menu_id: Option<i64>,
    pub role_id: Option<i64>,
    pub menu_id: Option<i64>,
    pub create_time: Option<DateTime<Local>>,
}
crud!(SysRoleMenu {});
