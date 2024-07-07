use chrono::Local;
use salvo::{Depot, Request};

use crate::{entity::shop::Shop, vo::shop_vo::ShopAddReq};

use super::{ContextHolder, DATE_FORMAT};

pub struct ShopService;

impl ShopService {
    pub async fn add(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let params = request.parse_json::<ShopAddReq>().await?;
        let context_holder = ContextHolder::build(depot);

        let shop = Shop {
            shop_id: None,
            shop_name: params.shop_name,
            shop_location: params.shop_location,
            create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
            org_id: context_holder.org_id,
            shop_business_time: params.shop_business_time,
            shop_contact: params.shop_contact,
            shop_picture: params.shop_picture,
        };

        let result = shop.add().await?;
        Ok(())
    }
}
