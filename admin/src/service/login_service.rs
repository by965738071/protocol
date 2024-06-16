use jsonwebtoken::{EncodingKey, Header};
use salvo::{Depot, Request};

use common::appconfig::CONFIG;

use crate::{config::handler::Claims, entity::sys_user::SysUser, vo::login_vo::LoginReq};
use crate::entity::sys_menu::SysMenu;
use crate::entity::sys_role::SysRole;
use crate::vo::sys_menu_vo::MenuVo;

pub struct LoginService {}

impl LoginService {
    pub async fn login(request: &mut Request, depot: &mut Depot) -> anyhow::Result<String> {
        let login_req = request.parse_json::<LoginReq>().await?;
        if login_req.user_name.is_none() || login_req.password.is_none() || login_req.org_id.is_none() {
            return Err(anyhow::anyhow!(" params is none"));
        }
        let users = SysUser::query_user(login_req.user_name, login_req.org_id).await?;
        if let Some(user) = users {
            let role = SysRole::query_role(user.user_id, user.org_id).await?;
            if let Some(role) = role {
                let menus = Self::get_login_menu(role.role_id).await?;
                if let Some(menu) = menus {
                    if user.password.unwrap().eq(&login_req.password.unwrap()) {
                        let secret = &CONFIG.server.token.secret;
                        let token = jsonwebtoken::encode(&Header::default(), &Claims::new(login_req.org_id, user.user_id, role.role_id, Some(menu)), &EncodingKey::from_secret(secret.as_bytes()))?;
                        return Ok(token);
                    }
                } else {
                    return Err(anyhow::anyhow!("menus is none "));
                }
            } else {
                return Err(anyhow::anyhow!("role is none "));
            }
        }
        Err(anyhow::anyhow!("login error "))
    }

    pub async fn get_login_menu(role_id: Option<i64>) -> anyhow::Result<Option<Vec<MenuVo>>> {
        SysMenu::query_menus(role_id).await
    }

    pub async fn logout(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        Ok(())
    }
}
