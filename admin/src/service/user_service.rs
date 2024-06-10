use chrono::Local;
use rbatis::page::{Page, PageRequest};
use salvo::{Depot, Request};

use crate::{DB, entity::sys_user::SysUser, vo::sys_user_vo::{AddUserReqVo, SysUserPageReqVo}};
use crate::config::handler::Claims;
use crate::entity::sys_user_role::SysUserRole;

pub struct UserService {}

impl UserService {
    pub async fn page(request: &mut Request, depot: &mut Depot) -> anyhow::Result<Page<SysUser>> {
        let org_id = depot.get::<Claims>("claims").unwrap().org_id.unwrap();
        let payload = request.parse_json::<SysUserPageReqVo>().await?;
        let page_request = &PageRequest::new(
            payload.page_no.unwrap_or_default(),
            payload.page_size.unwrap_or(10),
        );
        let page = SysUser::select_page(DB.get().unwrap(), page_request, payload.account, payload.name, org_id).await?;
        Ok(page)
    }

    pub async fn add_user(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let add_user = request.parse_json::<AddUserReqVo>().await?;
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
            create_time: Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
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
            let _ =
                SysUserRole::insert_batch(DB.get().unwrap(), &collect, roles.len() as u64).await;
        }

        Ok(())
    }

    pub async fn del_user(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let value = request
            .query::<i64>("user_id")
            .ok_or_else(|| anyhow::anyhow!("user not found"))?;
        SysUserRole::delete_by_column(DB.get().unwrap(), "user_id", value).await?;
        SysUser::delete_by_column(DB.get().unwrap(), "user_id", value).await?;
        Ok(())
    }
}
