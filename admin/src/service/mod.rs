use std::any::Any;

use salvo::Depot;

use crate::config::handler_config::Claims;

pub mod login_service;
pub mod menu_service;
pub mod role_service;
pub mod user_service;
pub mod org_service;

pub static CLAIMS: &str = "claims";
pub static DATE_FORMAT: &str = "%Y-%m-%d %H:%M:%S";


pub async fn get_login_user(depot: &mut Depot) -> anyhow::Result<&Claims> {
    let claims = depot.get::<Claims>(CLAIMS).unwrap();
    Ok(claims)
}

pub async fn get_login_org(depot: &mut Depot) -> anyhow::Result<Option<i64>> {
    let claims = get_login_user(depot).await?;
    Ok(claims.org_id)
}

pub async fn get_login_user_role(depot: &mut Depot) -> anyhow::Result<Option<i64>> {
    let claims = get_login_user(depot).await?;
    Ok(claims.role_id)
}
pub async fn get_login_user_id(depot: &mut Depot) -> anyhow::Result<Option<i64>> {
    let claims = get_login_user(depot).await?;
    Ok(claims.user_id)
}