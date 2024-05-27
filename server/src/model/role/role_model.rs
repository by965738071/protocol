use ormlite::Model;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Model, Serialize, Deserialize)]
pub struct Role {
    pub role_id: i64,
    pub role_name: String,
}
