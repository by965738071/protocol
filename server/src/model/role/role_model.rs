use ormlite::{types::chrono::NaiveDateTime, Model};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Model, Serialize, Deserialize,Default)]
pub struct Role {
    pub role_id: Option<i64>,
    pub role_name: Option<String>,
    pub remark: Option<String>,
    pub create_time: Option<NaiveDateTime>,
}
