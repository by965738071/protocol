use anyhow::anyhow;
use chrono::Local;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

use crate::{
    entity::{fetch_page, Page, PaginationOptions},
    service::DATE_FORMAT,
    SQLX,
};

#[derive(Clone, Serialize, Deserialize, Debug, FromRow)]
pub struct DishType {
    pub dish_type_id: Option<i64>,
    pub dish_type_name: Option<String>,
    pub create_time: Option<String>,
    pub org_id: Option<i64>,
}

impl DishType {
    pub async fn new(dish_type_name: &str, org_id: Option<i64>) -> DishType {
        DishType {
            dish_type_id: None,
            dish_type_name: Some(dish_type_name.to_owned()),
            create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
            org_id,
        }
    }
    pub async fn add(&self) -> anyhow::Result<()> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;

        if Self::query_by_name(&self.dish_type_name.clone().unwrap())
            .await?
            .is_none()
        {
            let _ret =
                sqlx::query(r#"insert into dish_type(dish_type_name,create_time)values(?,?)"#)
                    .bind(&self.dish_type_name)
                    .bind(&self.create_time)
                    .execute(db)
                    .await?;
            log::info!("添加菜品类型结果:{:?}", _ret);
            return Ok(());
        }
        Err(anyhow!("添加菜品类型失败！"))
    }

    pub async fn query_by_name(dish_type_name: &str) -> anyhow::Result<Option<DishType>> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;
        let dish_type =
            sqlx::query_as::<_, DishType>(r#"select * from dish_type where dish_type_name = ?"#)
                .bind(dish_type_name)
                .fetch_optional(db)
                .await?;
        Ok(dish_type)
    }

    pub async fn query_page(
        &self,
        page_no: Option<i64>,
        page_size: Option<i64>,
    ) -> anyhow::Result<Page<DishType>> {
        let mut sql = "select * from dish_type where 1=1 ".to_string();

        if let Some(ref dish_type_name) = self.dish_type_name {
            sql.push_str(&format!(" and dish_type_name like '%{}%'", dish_type_name));
        }
        let pagination = PaginationOptions { page_no, page_size };
        let result = fetch_page::<DishType>(&sql, &pagination).await?;
        Ok(result)
    }
}
