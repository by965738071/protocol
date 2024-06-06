use rbatis::Page;
use salvo::{Depot, handler, Request};

use crate::{
    config::api_response::ApiResponse, entity::sys_user::SysUser, service::user_service::UserService,
};

#[handler]
pub async fn user_page(request: &mut Request, depot: &mut Depot) -> ApiResponse<Page<SysUser>> {
   let result =  UserService::page(request, depot).await;
    return result;
}

#[handler]
pub async fn add_user(request: &mut Request, depot: &mut Depot) -> ApiResponse<()> {
    UserService::add_user(request, depot).await
}

#[handler]
pub async fn del_user(request: &mut Request, depot: &mut Depot) -> ApiResponse<()> {
    UserService::del_user(request, depot).await
}
