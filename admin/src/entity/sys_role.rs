#![allow(clippy::too_many_arguments)]

use rbatis::{impl_select, impl_select_page};

use crate::vo::sys_role_vo::SysRolePageReq;

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SysRole {
    pub role_id: Option<i64>,
    pub role_name: Option<String>,
    pub parent_id: Option<i64>,
    pub create_time: Option<String>,
    pub state: Option<i64>,
    pub org_id: Option<i64>,
}
rbatis::crud!(SysRole {});
impl_select_page!(SysRole{role_page(req:SysRolePageReq) =>
    "`where org_id = #{org_id}`
        if req.role_name !='':
            and role_name = #{req.role_name}
        if req.state !='':
            and state = #{req.state}
        if !sql.contains('count'):
            ` order by create_time desc`
    "
});
impl_select!(SysRole{ get_roles_by_user(user_id:i64) ->Option => "
    select a.* from sys_role a left join sys_user_role b on a.role_id = b.role_id where user_id = #{user_id} 
"
});