use anyhow::anyhow;
use chrono::Local;
use salvo::{Depot, Request};
use sqlx::{Execute, QueryBuilder, Sqlite};

use crate::entity::{fetch_page, Page, PaginationOptions};
use crate::entity::dish::Dish;
use crate::entity::dish_type::DishType;
use crate::service::{ContextHolder, DATE_FORMAT};
use crate::vo::dish_type_vo::{DishTypeAddReq, DishTypeEditReq, DishTypeQueryPageReq};

pub struct DishTypeService;

impl DishTypeService {
    pub async fn add(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let dish_type_add_req = request.parse_json::<DishTypeAddReq>().await?;
        let user = ContextHolder::build(depot);
        let dish_type = DishType {
            dish_type_id: None,
            dish_type_name: dish_type_add_req.dish_type_name,
            create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
            org_id: user.org_id,
        };
        if let Ok(Some(_exist_dish_type)) = dish_type.query_by_name().await {
            return Err(anyhow!("已存在菜品类型"));
        }
        let result = dish_type.add().await;
        log::info!("添加菜品分类结果：{:?}",result);
        Ok(())
    }

    pub async fn edit(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let param = request.parse_json::<DishTypeEditReq>().await?;
        let user = ContextHolder::build(depot);
        let dish_type = DishType {
            dish_type_id: param.dish_type_id,
            dish_type_name: param.dish_type_name,
            create_time: None,
            org_id: user.org_id,
        };
        if let Ok(Some(_exist_dish_type)) = dish_type.query_by_name().await {
            return Err(anyhow!("已存在菜品类型"));
        }

        let result = dish_type.edit().await;
        log::info!("编辑菜品分类结果：{:?}",result);
        Ok(())
    }

    pub async fn query_by_id(request: &mut Request, depot: &mut Depot) -> anyhow::Result<Option<DishType>> {
        let dish_type_id = request.query::<i64>("dish_type_id");
        let dish_type = DishType {
            dish_type_id,
            ..Default::default()
        };
        let result = dish_type.query_by_id().await;
        result
    }

    pub async fn query_page(request: &mut Request, depot: &mut Depot) -> anyhow::Result<Page<DishType>> {
        let param = request.parse_json::<DishTypeQueryPageReq>().await?;

        let mut builder = QueryBuilder::<Sqlite>::new("select * from dish_type where 1=1 ");
        if let Some(ref dish_type_name) = param.dish_type_name {
            builder.push(&format!(" and dish_type_name like '%{}%'", dish_type_name));
        }
        if let Some(ref start_time) = param.start_time {
            builder.push(&format!(" and create_time >= '{}',", start_time));
        }
        if let Some(ref end_time) = param.end_time {
            builder.push(&format!(" and create_time >= '{}',", end_time));
        }
        let sql = builder.build().sql();
        let pagination = PaginationOptions { page_no: param.page_no, page_size: param.page_size };
        let page = fetch_page::<DishType>(sql, &pagination).await?;
        Ok(page)
    }
}
