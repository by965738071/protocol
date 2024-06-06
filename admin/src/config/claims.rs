use chrono::Local;
use salvo::{Depot, FlowCtrl, handler, Request, Response};
use salvo::jwt_auth::{JwtAuthDepotExt, JwtAuthState};
use serde::{Deserialize, Serialize};

use common::appconfig::CONFIG;

use crate::config::api_response::ApiResult;

#[derive(Serialize, Deserialize, Debug)]
pub struct Claims {
    pub user_id: i64,
    pub roles: Vec<i64>,
    pub exp: i64,
}

impl Claims {
    pub fn new(user_id: i64, roles: Vec<i64>) -> Self {
        let exp = Local::now().timestamp() + CONFIG.server.token.expire * 60;
        Claims {
            user_id,
            roles,
            exp,
        }
    }
}

#[handler]
pub async fn claims_auth_handler(request: &mut Request, response: &mut Response, depot: &mut Depot, ctrl: &mut FlowCtrl) -> ApiResult<()> {
    match depot.jwt_auth_state() {
        JwtAuthState::Authorized => { ApiResult::<()>::success(None, None) }
        JwtAuthState::Unauthorized => { ApiResult::error("not auth".to_string()) }
        JwtAuthState::Forbidden => { ApiResult::error("not permission error".to_string()) }
    }
}
