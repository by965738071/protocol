use salvo::{Depot, handler, Request, Response};

use crate::config::api_response::ApiResult;
use crate::service::login_service::LoginService;

#[handler]
pub async fn login(
    request: &mut Request, depot: &mut Depot, response: &mut Response, ) -> ApiResult<String> {
    let login_result = LoginService::login(request, depot).await;
    return ApiResult::from(login_result);
}

#[handler]
pub async fn logout(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let logout_result = LoginService::logout(request, depot).await;
    ApiResult::from(logout_result)
}

pub async fn user_role_menus(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    todo!()
}
