use common::dbconfig::DB;
use ormlite::{Acquire, Model};

 

use crate::http::http::ApiResponse;

use super::user_model::{UserReqVo, User};

pub struct UserControl {
    pub user: User,
}

impl UserControl {
    pub async fn testdb() -> ApiResponse<Vec<User>> {
        let db = DB.get().unwrap();
        let ret = User::select()
            .where_("user_id < ?")
            .bind(1000)
            .fetch_all(db)
            .await;
        ApiResponse::from(ret)
    }

    pub async fn login() -> ApiResponse<String> {
        
        let token: Result<String, ormlite::Error> = Ok("".to_string());
        ApiResponse::from(token)
    }
}
