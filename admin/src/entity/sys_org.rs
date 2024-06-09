#![allow(clippy::too_many_arguments)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SysOrg {
    pub org_id: Option<i64>,
    pub org_name: Option<String>,
    pub create_time: Option<String>,
    pub remark: Option<String>,
}
rbatis::crud!(SysOrg{});
rbatis::impl_select_page!(SysOrg{ org_page(org_name:Option<String>) =>
    "
    `where 1=1 `
    if org_name !=null:
        org_name = #{org_name}
    "
});