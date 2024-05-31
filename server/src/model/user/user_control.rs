use axum::{extract::Request, Json};
use common::dbconfig::DB;
use ormlite::Model;

use crate::http::middle::{ApiResponse, Claims};

use super::user_model::{LoginRequest, User};

pub struct UserControl {
    pub user: User,
}

impl UserControl {
    /// test db
    pub async fn testdb() -> ApiResponse<Vec<User>> {
        let db = DB.get().unwrap();
        let ret = User::select()
            .where_("user_id < ?")
            .bind(1000)
            .fetch_all(db)
            .await;
        ApiResponse::from(ret)
    }
    /// 登录接口
    pub async fn login(Json(payload): Json<LoginRequest>) -> ApiResponse<String> {
        if payload.user_name.is_none() || payload.password.is_none() {
            let result: ApiResponse<String> =
                ApiResponse::error_code("user_name or passowrd error ".to_string(), 401);
            return result;
        }
        let login = User::login(payload).await;
        ApiResponse::from(login)
    }

    pub async fn test_token(request: Request) {
        let token = request.extensions().get::<Claims>();
        println!("token = {:?}", token);
    }
}
