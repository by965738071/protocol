use salvo::{handler, Depot, Request};

use crate::config::api_response::ApiResult;
use crate::service::role_service::RoleService;

#[handler]
pub async fn add_role(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    ApiResult::from(RoleService::add_role(request, depot).await)
}

#[handler]
pub async fn del_role(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    ApiResult::from(RoleService::del_role(request, depot).await)
}
