use anyhow::anyhow;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use sqlx::Sqlite;
use sqlx::sqlite::SqliteQueryResult;

use crate::{
    entity::{fetch_page, Page, PaginationOptions}
    ,
    SQLX,
};

#[derive(Clone, Serialize, Deserialize, Debug, Default, FromRow)]
pub struct DishType {
    pub dish_type_id: Option<i64>,
    pub dish_type_name: Option<String>,
    pub create_time: Option<String>,
    pub org_id: Option<i64>,
}

impl DishType {
    pub async fn add(&self) -> anyhow::Result<SqliteQueryResult> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;
        let ret =
            sqlx::query(r#"insert into dish_type(dish_type_name,create_time)values(?,?)"#)
                .bind(&self.dish_type_name)
                .bind(&self.create_time)
                .execute(db)
                .await?;
        Ok(ret)
    }

    pub async fn edit(&self) -> anyhow::Result<SqliteQueryResult> {
        let db = SQLX.get().ok_or(anyhow!("db error"))?;
        let result = sqlx::query(r#" update dish_type set name = ? where org_id = ? and dish_type_id = ? "#)
            .bind(&self.dish_type_name)
            .bind(self.org_id)
            .bind(self.dish_type_id)
            .execute(db).await?;
        Ok(result)
    }

    pub async fn query_by_name(&self) -> anyhow::Result<Option<DishType>> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;
        let dish_type =
            sqlx::query_as::<_, DishType>(r#"select * from dish_type where dish_type_name = ? and org_id = ?"#)
                .bind(&self.dish_type_name)
                .bind(&self.org_id)
                .fetch_optional(db)
                .await?;
        Ok(dish_type)
    }

    pub async fn query_by_id(&self) -> anyhow::Result<Option<DishType>> {
        let db = SQLX.get().ok_or(anyhow!("db error"))?;
        let option = sqlx::query_as::<Sqlite, DishType>(r#"select * from dish_type where id = ?"#)
            .bind(self.dish_type_id).fetch_optional(db).await?;
        Ok(option)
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
