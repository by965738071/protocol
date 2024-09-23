use anyhow::anyhow;
use chrono::Local;
use ormlite::model::ModelBuilder;
use salvo::{Depot, Request};
use sqlx::{Pool, Sqlite};
use ormlite::Model;
use crate::entity::sys_user::SysUserBuilder;
use crate::{entity::sys_user::SysUser, SQLX, vo::sys_user_vo::SysUserPageReqVo};
use crate::config::handler_config::Claims;
use crate::entity::Page;
use crate::entity::sys_user_role::{SysUserRole, SysUserRoleBuilder};
use crate::service::{get_login_org, DATE_FORMAT};
use crate::vo::sys_user_vo::AddUserReqVo;

pub struct UserService<'a> {
    db: Option<&'a Pool<Sqlite>>,
}

impl<'a> UserService<'a> {
    pub async fn new() -> Self {
        UserService { db: SQLX.get() }
    }
    pub async fn page(request: &mut Request, depot: &mut Depot) -> anyhow::Result<Page<SysUser>> {
        let org_id = get_login_org(depot).await?;
        if let Some(org) = org_id {
            let payload = request.parse_json::<SysUserPageReqVo>().await?;
            let pages = SysUser::query_page(org, payload).await?;
            Ok(pages)
        } else {
            Err(anyhow!("org is null"))
        }
    }

    pub async fn add_user(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let add_user = request.parse_json::<AddUserReqVo>().await?;
        let current_user = depot.get::<Claims>("claims").unwrap();
        let pool = SQLX.get().ok_or(anyhow!("db error"))?;
        let sys_user = SysUser {
            user_id: None,
            user_name: add_user.user_name,
            password: add_user.password,
            name: add_user.name,
            phone: add_user.phone,
            admin: add_user.admin,
            remark: add_user.remark,
            state: Some(0),
            create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
            org_id: current_user.org_id,
        }.insert(pool).await?;

        // add roles ;
        if let Some(roles) = add_user.roles {
            let collect: Vec<SysUserRole> = roles
                .iter()
                .map(|f| {
                    SysUserRole {
                        user_role_id: None,
                        user_id: sys_user.user_id,
                        role_id: Some(*f),
                        create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
                    }
                }).collect();
            for x in collect.into_iter() {
                x.insert(pool).await?;
            }
        }

        Ok(())
    }

    pub async fn del_user(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let pool = SQLX.get().ok_or(anyhow!("db error"))?;
        let value = request.query::<i64>("user_id").ok_or_else(|| anyhow::anyhow!("user not found"))?;
        
        SysUserBuilder::default().user_id(Some(value)).build().delete(pool).await?;
        SysUserRoleBuilder::default().user_id(Some(value)).build().delete(pool).await?;
        Ok(())
    }
}
