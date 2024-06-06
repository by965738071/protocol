use anyhow::anyhow;
use chrono::Local;
use salvo::{Depot, Request};

use common::dbconfig::DB;

use crate::entity::sys_role::SysRole;
use crate::entity::sys_role_menu::SysRoleMenu;
use crate::vo::sys_role_vo::AddRoleReq;

pub struct RoleService {}

impl RoleService {
    pub async fn add_role(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let mut add_role_req = request.parse_json::<AddRoleReq>().await?;
        let mut sys_role = SysRole {
            role_id: None,
            role_name: add_role_req.role_name,
            parent_id: add_role_req.parent_id,
            create_time: Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
            state: Some(1),
            org_id: Some(1),
        };
        let result = SysRole::insert(DB.get().unwrap(), &sys_role).await?;
        // insert menus
        if let Some(menus) = add_role_req.menus {
            let sys_role_menus = menus
                .iter()
                .map(|f| SysRoleMenu {
                    role_menu_id: None,
                    role_id: Some(result.last_insert_id.as_i64().unwrap()),
                    menu_id: Some(*f),
                    create_time: Some(Local::now()),
                })
                .collect::<Vec<SysRoleMenu>>();
            SysRoleMenu::insert_batch(
                DB.get().unwrap(),
                &sys_role_menus,
                sys_role_menus.len() as u64,
            )
                .await?;
        }
        Ok(())
    }

    pub async fn del_role(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let role = request
            .query::<i64>("role_id")
            .ok_or(anyhow!("role not found"))?;
        //TODO  if some user using role   stop delete;
        let _ = SysRole::delete_by_column(DB.get().unwrap(), "role_id", role).await;
        Ok(())
    }
}
