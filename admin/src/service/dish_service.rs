use chrono::Local;
use salvo::{http::request, Depot, Request};
use sqlx::{query, sqlite::SqliteQueryResult};

use crate::{
    config::api_config::ApiResult,
    entity::{dish::Dish, fetch_page, Page, PaginationOptions},
    service::get_login_user,
    vo::dish_vo::{DishAddReq, DishEditReq, DishQueryPageReq, DishQueryPageRet},
    SQLX,
};

use super::{ContextHolder, DATE_FORMAT};

pub struct DishService {}

impl DishService {
    pub async fn add(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let user = get_login_user(depot).await?;
        let dish_add_req = request.parse_json::<DishAddReq>().await?;

        let dish = Dish {
            dish_id: None,
            dish_name: dish_add_req.dish_name,
            dish_price: dish_add_req.dish_price,
            dish_picture: dish_add_req.dish_picture,
            dish_type_id: dish_add_req.dish_type_id,
            shop_id: dish_add_req.shop_id,
            create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
            org_id: user.org_id,
        };

        //如果一个店铺添加过这个菜品，则提示
        let exist_dish = dish.query_by_dish_name_and_shop_id().await?;
        if exist_dish.is_some() {
            return Err(anyhow::anyhow!("dish name is exist"));
        }
        let result = dish.add().await?;
        log::info!("添加菜品结果：{:?}", result);
        Ok(())
    }
    pub async fn edit(request: &mut Request, _depot: &mut Depot) -> anyhow::Result<()> {
        let dish_edit_req = request.parse_json::<DishEditReq>().await?;
        let dish = Dish {
            dish_id: dish_edit_req.dish_id,
            dish_name: dish_edit_req.dish_name,
            dish_price: dish_edit_req.dish_price,
            dish_picture: dish_edit_req.dish_picture,
            dish_type_id: dish_edit_req.dish_type_id,
            shop_id: None,
            org_id: None,
            create_time: None,
        };
        if dish.dish_id.is_none() {
            return Err(anyhow::anyhow!("dish_id is none"));
        }
        dish.edit().await?;
        Ok(())
    }

    pub async fn query_page(
        request: &mut Request,
        depot: &mut Depot,
    ) -> anyhow::Result<Page<DishQueryPageRet>> {
        let dish_query_page_vo = request.parse_json::<DishQueryPageReq>().await?;

        let context_holder = ContextHolder::build(depot);

        let mut sql = r#"select a.*,b.dish_type_name,c.shop_name from dish a 
                                left join dish_type b on a.dish_type_id = b.dish_type_id 
                                left join shop c on a.shop_id = c.shop_id   where 1=1  "#
            .to_string();

        if context_holder.admin.unwrap().is_general_admin() {
            sql.push_str(&format!(
                " and org_id = {} ",
                context_holder.org_id.unwrap()
            ));
        }

        if let Some(ref dish_name) = dish_query_page_vo.dish_name {
            sql.push_str(&format!(" and a.dish_name like '%{}%' ", dish_name));
        }
        if let Some(dish_price) = dish_query_page_vo.dish_price {
            sql.push_str(&format!(" and a.dish_price = '%{}%' ", dish_price));
        }
        if let Some(dish_type_name) = dish_query_page_vo.dish_type_name {
            sql.push_str(&format!(
                " and b.dish_type_name like  '%{}%' ",
                dish_type_name
            ));
        }
        if let Some(shop_name) = dish_query_page_vo.shop_name {
            sql.push_str(&format!(" and c.shop_id = {} ", shop_name));
        }
        let option = PaginationOptions {
            page_no: dish_query_page_vo.page_no,
            page_size: dish_query_page_vo.page_size,
        };
        let page = fetch_page::<DishQueryPageRet>(&sql, &option).await?;
        Ok(page)
    }

    pub async fn query_by_dish_id(request: &mut Request) -> anyhow::Result<Option<Dish>> {
        let dish_id: Option<i64> = request.query::<i64>("dish_id");

        let dish = Dish {
            dish_id,
            ..Default::default()
        };
        let dish = dish.query_by_dish_id().await?;
        Ok(dish)
    }
}
