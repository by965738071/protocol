use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddSysOrgReq {
    pub org_name: Option<String>,
    pub remark: Option<String>,

}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrgPageReq {
    pub page_no: Option<i64>,
    pub page_size: Option<i64>,
    pub org_name: Option<String>,
}