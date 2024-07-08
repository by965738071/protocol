use chrono::Local;
use serde::{Deserialize, Serialize};
use sqlx::{Execute, QueryBuilder, Sqlite, sqlite::SqliteQueryResult};

use crate::{service::DATE_FORMAT, SQLX};

/// 菜品 entity
///
/// dish_id: 菜品id
///
/// dish_name: 菜品名称
///
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dish {
    pub dish_id: Option<i64>,
    pub dish_name: Option<String>,
    pub dish_price: Option<i64>,
    pub dish_picture: Option<String>,
    pub dish_type_id: Option<i64>,
    pub shop_id: Option<i64>,
    pub org_id: Option<i64>,
    pub create_time: Option<String>,
}

impl Dish {
    pub async fn new(
        dish_name: Option<String>,
        dish_price: Option<i64>,
        dish_picture: Option<String>,
        dish_type_id: Option<i64>,
        shop_id: Option<i64>,
        org_id: Option<i64>,
    ) -> Dish {
        Dish {
            dish_id: None,
            dish_name,
            dish_price,
            dish_picture,
            dish_type_id,
            shop_id,
            create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
            org_id,
        }
    }

    pub async fn add(&self) -> anyhow::Result<()> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;
        let result = sqlx::query(
            r#"insert into dish(dish_name,dish_price,
        dish_picture,dish_type_id,shop_id,org_id,create_time)values(?,?,?,?,?,?,?)"#,
        )
            .bind(&self.dish_name)
            .bind(self.dish_price)
            .bind(&self.dish_picture)
            .bind(self.dish_type_id)
            .bind(self.shop_id)
            .bind(self.org_id)
            .bind(&self.create_time)
            .execute(db)
            .await?;
        log::info!("添加菜品结果：{:?}", result);
        Ok(())
    }

    pub async fn edit(&self) -> anyhow::Result<SqliteQueryResult> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;

        let mut query_builder = QueryBuilder::<Sqlite>::new("update dish set ");

        if let Some(ref dish_name) = self.dish_name {
            query_builder.push(&format!(" dish_name = '{dish_name}',"));
        }
        if let Some(ref dish_picture) = self.dish_picture {
            query_builder.push(&format!("dish_picture= '{dish_picture}',"));
        }
        if let Some(dish_price) = self.dish_price {
            query_builder.push(&format!(" dish_price='{dish_price}',"));
        }

        if let Some(dish_type_id) = self.dish_type_id {
            query_builder.push(&format!(" dish_type_id='{dish_type_id}',"));
        }

        let mut builder_sql = query_builder.build().sql().trim_end_matches(",").to_string();
        if let Some(dish_id) = self.dish_id {
            builder_sql.push_str(&format!(" where dish_id = {dish_id}"));
        }
        let result = sqlx::query(&builder_sql).execute(db).await?;
        Ok(result)
    }
}
