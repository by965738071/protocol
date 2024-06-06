use salvo::{Depot, handler, Request};

use crate::config::api_response::ApiResponse;
use crate::service::login_service::LoginService;

#[handler]
pub async fn login(request: &mut Request,depot:&mut Depot) -> ApiResponse<String> {
    let login_result = LoginService::login(request,depot).await;
    return login_result;
}

#[handler]
pub async fn logout(request: &mut Request,depot:&mut Depot) -> ApiResponse<()> {
    let logout_result = LoginService::logout(request,depot).await;
   return logout_result;
}

pub async fn user_role_menus (request:&mut Request,depot: &mut Depot) ->ApiResponse<()> {
    todo!()
}
