use anyhow::anyhow;
use salvo::{Depot, Request};
use sqlx::{Pool, Sqlite};

use crate::{entity::sys_user::SysUser, SQLX, vo::sys_user_vo::SysUserPageReqVo};
use crate::entity::Page;
use crate::service::get_login_org;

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
        /* let add_user = request.parse_json::<AddUserReqVo>().await?;
         let current_user = depot.get::<Claims>("claims").unwrap();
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
         };
         let result = SysUser::insert(DB.get().unwrap(), &sys_user).await?;
         // add roles ;
         if let Some(roles) = add_user.roles {
             let collect: Vec<SysUserRole> = roles
                 .iter()
                 .map(|f| SysUserRole {
                     user_role_id: None,
                     user_id: result.last_insert_id.as_i64(),
                     role_id: Some(*f),
                     create_time: Some(Local::now()),
                 })
                 .collect();
             SysUserRole::insert_batch(DB.get().unwrap(), &collect, roles.len() as u64).await?;
         }
 */
        Ok(())
    }

    pub async fn del_user(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        /* let value = request
             .query::<i64>("user_id")
             .ok_or_else(|| anyhow::anyhow!("user not found"))?;
         SysUserRole::delete_by_column(DB.get().unwrap(), "user_id", value).await?;
         SysUser::delete_by_column(DB.get().unwrap(), "user_id", value).await?;*/
        Ok(())
    }
}
