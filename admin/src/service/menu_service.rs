use salvo::{Depot, Request};

use crate::entity::Page;
use crate::entity::sys_menu::SysMenu;
use crate::vo::sys_menu_vo::SysMenuPageReq;

pub struct MenuService {}

impl MenuService {
    pub async fn add_menu(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let mut menu = request.parse_json::<SysMenu>().await?;
        Ok(())
    }

    pub async fn del_menu(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let menu_id = request
            .query::<i64>("menu_id")
            .ok_or(anyhow::anyhow!("menu not found "))?;
        Ok(())
    }

    pub async fn menu_page(
        request: &mut Request,
        depot: &mut Depot,
    ) -> anyhow::Result<Page<SysMenu>> {
        let menu_page_req = request.parse_json::<SysMenuPageReq>().await?;


        Ok(todo!())
    }
}
