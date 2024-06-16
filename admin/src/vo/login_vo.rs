use crate::vo::sys_menu_vo::MenuVo;

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct LoginReq {
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub org_id: Option<i64>,
}


#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct UserRolesMenusVo {
    pub user_id: Option<i64>,
    pub admin: Option<i64>,
    pub role_id: Option<i64>,
    pub role_name: Option<String>,
    pub menus: Vec<MenuVo>,
}
