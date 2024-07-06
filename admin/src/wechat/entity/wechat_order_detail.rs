use serde::Deserialize;
use serde::Serialize;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WechatOrderDetail {
    pub wechat_order_detail_id: Option<i64>,
    pub wechat_order_id: Option<i64>,
    pub dishes:Option<i64>,
    
}
