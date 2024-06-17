#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SysMenuPageReq {
    pub page_no: Option<i64>,
    pub page_size: Option<i64>,
    pub menu_name: Option<String>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct MenuVo {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub path: Option<String>,
    pub parent_id: Option<i64>,
    pub children: Vec<MenuVo>,
}