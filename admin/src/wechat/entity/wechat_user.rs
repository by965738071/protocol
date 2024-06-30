use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WechatUser {
    user_id: Option<i64>,
    user_name: Option<String>,
    open_id: Option<String>,
    head_img: Option<String>,
    create_time: Option<String>,
}


impl WechatUser {
    pub async fn insert_wechat_user(wechat_user: WechatUser) -> anyhow::Result<()> {
        Ok(())
    }

    pub async fn query_by_open_id() -> anyhow::Result<Option<WechatUser>> {
        Ok(todo!())
    }
}