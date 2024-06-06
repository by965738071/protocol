use chrono::{DateTime, Local};
use rbatis::impl_select_page;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SysMenu {
    pub menu_id: Option<i64>,
    pub parent_id: Option<i64>,
    pub menu_name: Option<String>,
    pub permission: Option<String>,
    pub path: Option<String>,
    pub create_time: Option<DateTime<Local>>,
    pub org_id: Option<i64>,
}
rbatis::crud!(SysMenu {});
impl_select_page!(SysMenu{select_page(name:Option<String>,org_id:Option<i64>) =>
    "`where org_id = #{org_id}`
    if name !='' :
        and name like #{'%'+name+'%'}
    if !sql.contains('count'):
        ` order by create_date desc`
   "
});
