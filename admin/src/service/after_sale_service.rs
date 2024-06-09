use rbatis::{Page, PageRequest};
use salvo::{Depot, Request};

use common::dbconfig::DB;

use crate::config::handler::Claims;
use crate::entity::after_sale::AfterSale;
use crate::vo::after_sale_vo::AfterSalePageReq;

pub struct AfterSaleService {}

impl AfterSaleService {
    pub async fn apply_page(request: &mut Request, depot: &mut Depot) -> anyhow::Result<Page<AfterSale>> {
        let after_req = request.parse_json::<AfterSalePageReq>().await?;
        let page_req = PageRequest::new(after_req.page_no.unwrap_or(1), after_req.page_size.unwrap_or(10));
        let page = AfterSale::page(DB.get().unwrap(), &page_req, after_req.state, after_req.start_after_time, after_req.end_after_time).await?;
        return Ok(page);
    }

    /// 申请售后
    pub async fn apply(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let mut sale = request.parse_json::<AfterSale>().await?;
        sale.state = Some(1);
        let claims = depot.get::<Claims>("claims").unwrap();
        let user_id = claims.user_id.unwrap();
        let exist = AfterSale::query_by_state_user(DB.get().unwrap(), user_id, sale.device_id.unwrap()).await?;
        if exist.len() > 0 {
            return Err(anyhow::anyhow!("已申请"));
        }
        sale.user_id = claims.user_id;
        let sale = AfterSale::insert(DB.get().unwrap(), &sale).await?;
        Ok(())
    }
    ///平台管理员审核通过
    pub async fn finished(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let after_id = request.query::<i64>("after_id").ok_or(anyhow::anyhow!("after_id not found"))?;
        let after_sale = AfterSale {
            after_id: Some(after_id),
            user_id: None,
            device_id: None,
            after_time: None,
            device_detail: None,
            factory_address: None,
            factory_contacts: None,
            factory_phone: None,
            customer_address: None,
            customer_contacts: None,
            customer_phone: None,
            state: Some(1),
        };
        AfterSale::update_state(DB.get().unwrap(), &after_sale, after_id, 0).await?;
        Ok(())
    }
}