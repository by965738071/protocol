#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct LoginReq {
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub org_id: Option<i64>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MenuVo {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub path: Option<String>,
    pub parent_id: Option<i64>,
    pub sub_menu: Vec<MenuVo>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct UserRolesMenusVo {
    pub user_id: Option<i64>,
    pub admin: Option<i64>,
    pub role_id: Option<i64>,
    pub role_name: Option<String>,
    pub menus: Vec<MenuVo>,
}
