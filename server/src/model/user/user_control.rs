use super::user_model::{User, UserReqVo};

pub struct UserControl {
    pub user: User,
}

impl UserControl {
    pub async fn add_user(user_req_vo: UserReqVo) ->anyhow::Result<()> {

        Ok(())
    }
}
