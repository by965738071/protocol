use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqliteQueryResult, QueryBuilder, Sqlite};

use crate::SQLX;

use super::Page;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Shop {
    pub shop_id: Option<i64>,
    pub shop_name: Option<String>,
    pub shop_location: Option<String>,
    pub shop_business_time: Option<String>,
    pub shop_contact: Option<String>,
    pub shop_picture: Option<String>,
    pub create_time: Option<String>,
    pub org_id: Option<i64>,
}

impl Shop {
    pub async fn add(&self) -> anyhow::Result<SqliteQueryResult> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;

        let result = sqlx::query::<Sqlite>(
            r#"insert into shop(shop_name,shop_location,shop_business_time,
        shop_contact,shop_picture,create_time,org_id)values(?,?,?,?,?,?,?)"#,
        )
        .bind(&self.shop_name)
        .bind(&self.shop_location)
        .bind(&self.shop_business_time)
        .bind(&self.shop_contact)
        .bind(&self.shop_picture)
        .bind(&self.create_time)
        .bind(self.org_id)
        .execute(db)
        .await?;
        Ok(result)
    }

    pub async fn edit(&self) -> anyhow::Result<SqliteQueryResult> {
        let db = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;
        let mut sql: QueryBuilder<Sqlite> = QueryBuilder::new(r#"update sop set "#);

        if let Some(ref shop_name) = self.shop_name {
            sql.push(" shop_name = ?,").push_bind(shop_name);
        }
        if let Some(ref shop_location) = self.shop_location {
            sql.push("shop_location = ?,").push_bind(shop_location);
        }
        if let Some(ref shop_picture) = self.shop_picture {
            sql.push("shop_picture = ?,").push_bind(shop_picture);
        }
        if let Some(ref shop_contact) = self.shop_contact {
            sql.push("shop_contact = ?,").push_bind(shop_contact);
        }
        if let Some(ref shop_business_time) = self.shop_business_time {
            sql.push("shop_business_time = ?,")
                .push_bind(shop_business_time);
        }
        let mut sql_str: String = sql.sql().chars().take(sql.sql().len() - 1).collect();
        sql_str.push_str(" where shop_id = ?");

        let result = sqlx::query(&sql_str).bind(self.shop_id).execute(db).await?;
        Ok(result)
    }

    pub async fn query_page(&self) -> anyhow::Result<Page<Shop>> {
        let mut builder = QueryBuilder::<Sqlite>::new("select * from shop where 1= 1 ");

        if let Some(ref shop_contact) = self.shop_contact {
            builder
                .push(" and shop_contact like '%?%'")
                .push_bind(shop_contact);
        }
        //TODO

        todo!()
    }

    pub async fn list(&self) -> anyhow::Result<Vec<Shop>> {
        todo!()
    }
}
