use anyhow::anyhow;
use salvo::Depot;
use std::any::Any;

use crate::config::handler_config::{AdminType, Claims};

pub mod login_service;
pub mod menu_service;
pub mod org_service;
pub mod role_service;

pub mod user_service;

pub static CLAIMS: &str = "claims";
pub static DATE_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

pub struct ContextHolder<'a> {
    depot: &'a mut Depot,
    pub org_id: Option<i64>,
    pub user_id: Option<i64>,
    pub admin: Option<AdminType>,
}

impl<'a> ContextHolder<'a> {
    pub fn build(depot: &mut Depot) -> ContextHolder {
        let claims = depot.get::<Claims>(CLAIMS).unwrap();

        ContextHolder {
            org_id: claims.user_id,
            user_id: claims.org_id,
            admin: claims.admin,
            depot,
        }
    }
}

pub async fn get_login_user(depot: &mut Depot) -> anyhow::Result<&Claims> {
    let claims = depot.get::<Claims>(CLAIMS);
    match claims {
        Ok(c) => { Ok(c) }
        Err(e) => {
            Err(anyhow!("user error"))
        }
    }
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
