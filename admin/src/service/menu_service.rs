use chrono::Local;
use salvo::{Depot, Request};

use crate::entity::{fetch_page, Page, PaginationOptions};
use crate::entity::sys_menu::SysMenu;
use crate::service::DATE_FORMAT;
use crate::SQLX;
use crate::vo::sys_menu_vo::SysMenuPageReq;

pub struct MenuService {}

impl MenuService {
    pub async fn add_menu(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let mut menu = request.parse_json::<SysMenu>().await?;
        let db = SQLX.get().unwrap();
        let format = Local::now().format(DATE_FORMAT).to_string();
        let _result = sqlx::query(r#"INSERT INTO sys_menu(parent_id,menu_name,permission,path,create_time)VALUES(?,?,?,?,?)"#)
            .bind(menu.parent_id)
            .bind(menu.menu_name)
            .bind(menu.permission)
            .bind(menu.path)
            .bind(format).execute(db).await?;
        Ok(())
    }

    pub async fn del_menu(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let menu_id = request
            .query::<i64>("menu_id")
            .ok_or(anyhow::anyhow!("menu not found "))?;
        let db = SQLX.get().unwrap();
        sqlx::query(r#"delete from sys_menu where menu_id =?"#).bind(menu_id).execute(db).await?;
        Ok(())
    }

    pub async fn menu_page(
        request: &mut Request,
        depot: &mut Depot,
    ) -> anyhow::Result<Page<SysMenu>> {
        let menu_page_req = request.parse_json::<SysMenuPageReq>().await?;

        let paginate_option = PaginationOptions { page_no: menu_page_req.page_no, page_size: menu_page_req.page_size };
        let mut sql = r#"select * from sys_menu where 1=1 "#.to_string();
        if menu_page_req.menu_name.is_some() {
            sql.push_str(&format!("and menu_name like '%{}%'", menu_page_req.menu_name.unwrap()));
        }
        let page = fetch_page::<SysMenu>(&sql, &paginate_option).await?;
        Ok(page)
    }
}
