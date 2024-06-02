use ormlite::Model;
use serde::{Deserialize, Serialize};

#[derive(Debug, Model, Clone, Serialize, Deserialize, Default)]
#[ormlite(table = "user_role")]
pub struct UserRole {
    #[ormlite(primary_key)]
    pub user_role_id: Option<i64>,
    pub role_id: Option<i64>,
    pub user_id: Option<i64>,
    pub org_id:Option<i64>
}
