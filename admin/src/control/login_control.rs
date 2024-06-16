use salvo::{Depot, handler, Request, Response};

use crate::config::api_response::ApiResult;
use crate::config::handler::Claims;
use crate::service::login_service::LoginService;
use crate::vo::sys_menu_vo::MenuVo;

#[handler]
pub async fn login(request: &mut Request, depot: &mut Depot, response: &mut Response) -> ApiResult<String> {
    let login_result = LoginService::login(request, depot).await;
    return ApiResult::from(login_result);
}

#[handler]
pub async fn logout(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let logout_result = LoginService::logout(request, depot).await;
    ApiResult::from(logout_result)
}

#[handler]
pub async fn user_tree_menu(request: &mut Request, depot: &mut Depot) -> ApiResult<Option<Vec<MenuVo>>> {
    let claims = depot.get::<Claims>("claims").unwrap();
    let menu = LoginService::get_login_menu(claims.role).await;
    ApiResult::from(menu)
}
