use axum::{extract::Request, response::IntoResponse, Extension, Json, RequestExt};

use crate::http::middle::{ApiResponse, Claims};

use super::user_model::{
    AddUserRolesRequest, DeleteUserRequest, LoginRequest, SearchUserPageRequest, User,
};

pub struct UserControl {
    pub user: User,
}

impl UserControl {
    /// 添加用户
    pub async fn add_user(
        Json(add_user_request): Json<AddUserRolesRequest>,
        extensions: Extension<Option<Claims>>,
    ) -> impl IntoResponse {
        let result = User::add_user_roles(add_user_request, extensions).await;
        ApiResponse::from(result)
    }

    pub async fn delete_user(
        Json(delete_user_request): Json<DeleteUserRequest>,
        extensions: Extension<Claims>,
    ) -> impl IntoResponse {
        let result = User::delete_user(delete_user_request, request).await;
        ApiResponse::from(result)
    }

    pub async fn find_page(
        Json(search_user_page): Json<SearchUserPageRequest>,
        extensions: Extension<Claims>,
    ) -> impl IntoResponse {
        let result = User::find_page(search_user_page, request).await;

        ApiResponse::from(result)
    }

    /// 登录接口
    pub async fn login(
        
        Json(login_request): Json<LoginRequest>,
    ) -> impl IntoResponse {
        let login = User::login(login_request).await;
        ApiResponse::from(login)
    }
}
