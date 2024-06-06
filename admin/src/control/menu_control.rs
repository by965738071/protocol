use salvo::{Depot, handler};
use salvo::Request;

use crate::config::api_response::ApiResponse;
use crate::service::menu_service::MenuService;

#[handler]
pub async fn add_menu(request: &mut Request, depot: &mut Depot) -> ApiResponse<()> {
    MenuService::add_menu(request, depot).await
}

#[handler]
pub async fn del_menu(request: &mut Request, depot: &mut Depot) -> ApiResponse<()> {
    MenuService::del_menu(request, depot).await
}
