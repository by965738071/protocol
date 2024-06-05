use salvo::{handler, Request};

use crate::config::api_response::ApiResult;
use crate::service::role_service::RoleService;

#[handler]
pub async fn add_role(request: &mut Request) -> ApiResult<()> {
    let result = RoleService::add_role(request).await;
    ApiResult::from(result)
}

#[handler]
pub async fn del_role(request: &mut Request) -> ApiResult<()> {
    let result = RoleService::del_role(request).await;
    ApiResult::from(result)
}
