use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ShopAddReq {
    pub shop_name: Option<String>,
    pub shop_location: Option<String>,
    pub shop_business_time: Option<String>,
    pub shop_contact: Option<String>,
    pub shop_picture: Option<String>,
}
