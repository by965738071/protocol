use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::{service::DATE_FORMAT, SQLX};

/// 菜品 entity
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
        .bind(&self.dish_price)
        .bind(&self.dish_picture)
        .bind(&self.dish_type_id)
        .bind(&self.shop_id)
        .bind(&self.org_id)
        .bind(&self.create_time)
        .execute(db)
        .await?;
        log::info!("添加菜品结果：{:?}", result);
        Ok(())
    }

    pub async fn edit(&self) -> anyhow::Result<()> {
        Ok(())
    }
    
}
