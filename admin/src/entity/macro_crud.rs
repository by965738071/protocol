use crate::SQLX;
use crate::util::snake::snake_case;

macro_rules! crud_operations {
    ($struct_name:ident) => {
        impl $struct_name {
            pub async fn insert(self) -> anyhow::Result<SqliteQueryResult> {
                let pool = SQLX.get().ok_or(anyhow::anyhow!("db error"))?;
                let mut query_str = format!("INSERT INTO {} (", snake_case(stringify!($struct_name)));

                
                // query!(
                //     "INSERT INTO {} (name, age) VALUES ($1, $2)",
                //     stringify!($struct_name),
                //     &self.name,
                //     &self.age
                // )
                // .execute(pool)
                // .await?;
                Ok(())
            }

            async fn edit(&self, pool: &Pool<Postgres>, id: i32) -> anyhow::Result<SqliteQueryResult> {
                let mut query_str = format!("UPDATE {} SET ", stringify!($struct_name));
                let mut sets = Vec::new();
                let mut params: Vec<&(dyn sqlx::Encode<'_, Postgres> + sqlx::Type<sqlx::Postgres> + Debug)> = Vec::new();

                if let Some(ref name) = self.name {
                    sets.push("name = ?");
                    params.push(name);
                }
                if let Some(age) = self.age {
                    sets.push("age = ?");
                    params.push(&age);
                }

                if sets.is_empty() {
                    println!("没有可更新的字段");
                    return Ok(());
                }

                query_str.push_str(&sets.join(", "));
                query_str.push_str(" WHERE id = ?");
                params.push(&id);

                query(&query_str)
                    .bind_all(params)
                    .execute(pool)
                    .await?;
                Ok(())
            }

            async fn delete(pool: &Pool<Postgres>, id: i32) ->anyhow::Result<SqliteQueryResult> {
                query!("DELETE FROM {} WHERE id = $1", stringify!($struct_name), id)
                    .execute(pool)
                    .await?;
                Ok(())
            }

            async fn find(pool: &Pool<Postgres>, id: i32) -> Result<Option<$struct_name>, sqlx::Error> {
                let user = query_as!(
                    $struct_name,
                    "SELECT name, age FROM {} WHERE id = $1",
                    stringify!($struct_name),
                    id
                )
                .fetch_optional(pool)
                .await?;
                Ok(user)
            }

            async fn page() ->anyhow::Result<Page<todo!()>> {

            }
        }
    };
}
