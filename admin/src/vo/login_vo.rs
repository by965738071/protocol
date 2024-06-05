use crate::service;

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct LoginReq {
    pub user_name: Option<String>,
    pub password: Option<String>,
}
