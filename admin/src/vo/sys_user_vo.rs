use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SysUserPageReqVo {
    pub page_no: Option<u64>,
    pub page_size: Option<u64>,
    pub account: Option<String>,
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AddUserReqVo {
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
    pub roles: Option<Vec<i64>>,
}
