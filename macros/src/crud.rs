use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};


pub fn crud_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    // 获取字段
    let fields = if let Data::Struct(data) = input.data {
        match data.fields {
            Fields::Named(fields_named) => {
                let named = fields_named.named;
                named.into_iter().map(|f| f.ident).collect::<Vec<_>>()
            }
            _ => {
                panic!("Only named fields are supported");
            }
        }
    } else {
        panic!("Only structs are supported");
    };

    let placeholders = (0..fields.len()).map(|_| "?").collect::<Vec<_>>().join(",");

    let gen = quote! {
        impl #name {
            pub async fn insert(self, pool: &sqlx::Pool<sqlx::Sqlite>) -> Result<(), sqlx::Error> {
                sqlx::query(format!("INSERT INTO {} ({}) VALUES ({})", stringify!(#name),
                    stringify!(#(#fields),*).replace(" ", ""),
                    #placeholders
                ).as_str().trim_end_matches(','))
                #(.bind(self.#fields))*
                .execute(pool)
                .await?;
                Ok(())
            }

            pub async fn read(pool: &sqlx::Pool<sqlx::Sqlite>) -> Result<Vec<#name>, sqlx::Error> {
                let items = sqlx::query_as::<_, #name>(format!("SELECT {} FROM {}", stringify!(#(#fields),*), stringify!(#name)).as_str())
                    .fetch_all(pool)
                    .await?;
                Ok(items)
            }

            pub async fn update(&self, pool: &sqlx::Pool<sqlx::Sqlite>, id: i32) -> Result<(), sqlx::Error> {
                let mut query = format!("UPDATE {} SET ", stringify!(#name));
                for field in stringify!(#(#fields),*).split(",") {
                    query.push_str(&format!("{} = ?, ", field));
                }
                query.pop(); // 移除最后的逗号
                query.pop(); // 移除最后的空格
                query.push_str(" WHERE id = ?");

                sqlx::query(&query)
                    #(.bind(self.#fields.clone()))*
                    .bind(id)
                    .execute(pool)
                    .await?;
                Ok(())
            }

            pub async fn delete(id: i32, pool: &sqlx::Pool<sqlx::Sqlite>) -> Result<(), sqlx::Error> {
                sqlx::query("DELETE FROM #name WHERE id = ?")
                    .bind(id)
                    .execute(pool)
                    .await?;
                Ok(())
            }
        }
    };

    gen.into()
}
