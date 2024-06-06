#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SysMenuPageReq {
    pub page_no: Option<u64>,
    pub page_size: Option<u64>,
    pub menu_name: Option<String>,
}
