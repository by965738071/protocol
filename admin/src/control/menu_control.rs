use salvo::Request;
use salvo::{handler, Depot};

use crate::config::api_response::ApiResult;
use crate::service::menu_service::MenuService;

#[handler]
pub async fn add_menu(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    ApiResult::from(MenuService::add_menu(request, depot).await)
}

#[handler]
pub async fn del_menu(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    ApiResult::from(MenuService::del_menu(request, depot).await)
}
