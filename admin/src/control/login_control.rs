use salvo::handler;

use crate::config::api_response::ApiResult;

#[handler]
pub fn login() -> ApiResult<String> {
    todo!()
}
