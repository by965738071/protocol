use chrono::Local;
use common::appconfig::CONFIG;
use serde::{Deserialize, Serialize};

use crate::entity::sys_menu::SysMenu;

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub user_id: i64,
    pub role: i64,
    pub menus: Vec<SysMenu>,
    pub exp: i64,
}

impl Claims {
    pub fn new(user_id: i64, role: i64, menus: Vec<SysMenu>) -> Self {
        let exp = Local::now().timestamp() + CONFIG.server.token.expire * 60;
        Claims {
            user_id,
            role,
            menus,
            exp,
        }
    }
}
