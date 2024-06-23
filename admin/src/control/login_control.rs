use salvo::{Depot, handler, Request};

use crate::config::api_config::ApiResult;
use crate::config::handler_config::Claims;
use crate::service::login_service::LoginService;
use crate::vo::sys_menu_vo::MenuVo;

#[handler]
pub async fn login(request: &mut Request, depot: &mut Depot) -> ApiResult<String> {
    let login_result = LoginService::login(request, depot).await;
    return ApiResult::from(login_result);
}

#[handler]
pub async fn logout(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let logout_result = LoginService::logout(request, depot).await;
    ApiResult::from(logout_result)
}

#[handler]
pub async fn user_tree_menu(depot: &mut Depot) -> ApiResult<Option<Vec<MenuVo>>> {
    let claims = depot.get::<Claims>("claims").unwrap();
    let menu = LoginService::get_login_menu(claims.role_id).await;
    ApiResult::from(menu)
}
