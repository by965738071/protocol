use crate::config::api_response::ApiResult;
use crate::service::menu_service::MenuService;
use salvo::handler;
use salvo::Request;

#[handler]
pub async fn add_menu(request: &mut Request) -> ApiResult<()> {
    let result = MenuService::add_menu(request).await;
    ApiResult::from(result)
}

#[handler]
pub async fn del_menu(request: &mut Request) -> ApiResult<()> {
    let result = MenuService::del_menu(request).await;
    ApiResult::from(result)
}
