use chrono::Local;
use rbatis::{Page, PageRequest};
use salvo::{Depot, Request};

use common::dbconfig::DB;

use crate::entity::sys_menu::SysMenu;
use crate::vo::sys_menu_vo::SysMenuPageReq;

pub struct MenuService {}

impl MenuService {
    pub async fn add_menu(request: &mut Request,depot:&mut Depot) -> anyhow::Result<()> {
        let mut menu = request.parse_json::<SysMenu>().await?;
        menu.org_id = Some(1);
        menu.create_time = Some(Local::now());
        SysMenu::insert(DB.get().unwrap(), &menu).await?;
        Ok(())
    }

    pub async fn del_menu(request: &mut Request,depot:&mut Depot) -> anyhow::Result<()> {
        let menu_id = request
            .query::<i64>("menu_id")
            .ok_or(anyhow::anyhow!("menu not found "))?;
        SysMenu::delete_by_column(DB.get().unwrap(), "menu_id", menu_id).await?;
        Ok(())
    }

    pub async fn menu_page(request: &mut Request,depot:&mut Depot) -> anyhow::Result<Page<SysMenu>> {
        let menu_page_req = request.parse_json::<SysMenuPageReq>().await?;
        let page_req = PageRequest::new(
            menu_page_req.page_no.unwrap_or(1),
            menu_page_req.page_size.unwrap_or(10),
        );
        let page = SysMenu::select_page(
            DB.get().unwrap(),
            &page_req,
            menu_page_req.menu_name,
            Some(1),
        )
        .await?;
        Ok(page)
    }
}
