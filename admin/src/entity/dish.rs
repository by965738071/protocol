use chrono::Local;
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqliteQueryResult, QueryBuilder, Sqlite};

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
            query_builder.push(" dish_name=").push_bind(dish_name);
            query_builder.push(",");
        }
        if let Some(ref dish_picture) = self.dish_picture {
            query_builder.push(" dish_picture=").push_bind(dish_picture);
            query_builder.push(",");
        }
        if let Some(dish_price) = self.dish_price {
            query_builder.push(" dish_price=").push_bind(dish_price);
            query_builder.push(",");
        }

        if let Some(dish_type_id) = self.dish_type_id {
            query_builder.push(" dish_type_id=").push_bind(dish_type_id);
            query_builder.push(",");
        }
        let sql: String = query_builder
            .sql()
            .chars()
            .take(query_builder.sql().len() - 1)
            .collect();
        println!("编辑菜品sql = {:?}", &sql);

        let result = sqlx::query(&sql).execute(db).await?;
        Ok(result)
    }
}
