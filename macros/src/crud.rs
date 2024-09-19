use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data, Fields};
use sqlx::sqlite::SqliteQueryResult;

pub fn snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i != 0 {
                result.push('_');
            }
            result.push(c.to_lowercase().next().unwrap());
        } else {
            result.push(c);
        }
    }

    
  
    result
}


pub fn crud_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let table = stringify!(name);
    let table_name = snake_case(table);
     
    let fields = if let Data::Struct(data) = input.data {
        if let Fields::Named(fields) = data.fields {
            fields.named.iter().map(|field| {
                let field_name = &field.ident;
                quote! {
                    #field_name,
                }
            }).collect::<Vec<_>>()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    let field_names = fields.clone();
    let field_names_str = field_names.iter().map(|f| quote! { stringify!(#f) }).collect::<Vec<_>>();

    let expanded = quote! {
        impl #name {
            pub async fn insert(self,pool: &sqlx::Pool<Sqlite>) -> anyhow::Result<SqliteQueryResult> {
                let mut sql = format!("INSERT INTO {}(",table_name);
                let fields_sp = field_names_str.join(',');
                sql.push_str(fields_sp);
                sql.push_str(")VALUES(");
                for i in 0..field_names_str.len(){
                    sql.push_str("?,");
                }
                sql.pop();
                sql.push_str(")");

                println!("sql = {:?}",&sql);

                let result = sqlx::query!(
                    "INSERT INTO #name (name, age) VALUES ($1, $2) RETURNING *",
                    self.name,
                    self.age
                )
                .execute(pool)
                .await?;

                Ok(Self {
                    #(#field_names),*
                })
            }

            pub async fn read(pool: &sqlx::PgPool, id: i32) -> Result<Option<Self>, sqlx::Error> {
                let result = sqlx::query_as!(
                    Self,
                    "SELECT * FROM #name WHERE id = $1",
                    id
                )
                .fetch_optional(pool)
                .await?;

                Ok(result)
            }

            pub async fn update(&self, pool: &sqlx::PgPool, id: i32) -> Result<(), sqlx::Error> {
                sqlx::query!(
                    "UPDATE #name SET name = $1, age = $2 WHERE id = $3",
                    self.name,
                    self.age,
                    id
                )
                .execute(pool)
                .await?;
                Ok(())
            }

            pub async fn delete(pool: &sqlx::PgPool, id: i32) -> Result<(), sqlx::Error> {
                sqlx::query!(
                    "DELETE FROM #name WHERE id = $1",
                    id
                )
                .execute(pool)
                .await?;
                Ok(())
            }
        }
    };

    TokenStream::from(expanded)
}
