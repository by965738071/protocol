#![allow(clippy::too_many_arguments)]

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SysOrg {
    pub org_id: Option<i64>,
    pub org_name: Option<String>,
    pub create_time: Option<String>,
    pub remark: Option<String>,
} 