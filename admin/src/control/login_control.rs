use salvo::{handler, Request};

use crate::{config::api_response::ApiResult, service::login_service::LoginService};

#[handler]
pub async fn login(request: &mut Request) -> ApiResult<String> {
    let login_result = LoginService::login(request).await;
    ApiResult::from(login_result)
}

#[handler]
pub async fn logout(request: &mut Request) -> ApiResult<()> {
    let logout_result = LoginService::logout(request).await;
    ApiResult::from(logout_result)
}
