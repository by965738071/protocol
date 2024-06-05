use rbatis::Page;
use salvo::{handler, Request};

use crate::{config::api_response::ApiResult, entity::sys_user::SysUser, service::user_service::UserService};

#[handler]
pub async fn user_page(request: &mut Request) -> ApiResult<Page<SysUser>> {
    let result = UserService::page(request).await;
    ApiResult::from(result)
}

#[handler]
pub async fn add_user(request: &mut Request) ->ApiResult<()>{
    let result = UserService::add_user(request).await;
    ApiResult::from(result)
}
#[handler]
pub async fn del_user(request: &mut Request) ->ApiResult<()> {
    let result =UserService::del_user(request).await;
    ApiResult::from(result)
}