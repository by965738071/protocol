use salvo::{Depot, handler, Request};

use crate::config::api_response::ApiResponse;
use crate::service::role_service::RoleService;

#[handler]
pub async fn add_role(request: &mut Request, depot: &mut Depot) -> ApiResponse<()> {
    RoleService::add_role(request, depot).await
}

#[handler]
pub async fn del_role(request: &mut Request, depot: &mut Depot) -> ApiResponse<()> {
    RoleService::del_role(request, depot).await
}
