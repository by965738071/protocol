use jsonwebtoken::{EncodingKey, Header};
use rbs::Value;
use salvo::{Depot, Request};

use common::appconfig::CONFIG;

use crate::{config::handler::Claims, DB, entity::sys_user::SysUser, vo::login_vo::LoginReq};
use crate::entity::sys_role::SysRole;

pub struct LoginService {}

impl LoginService {
    pub async fn login(request: &mut Request, depot: &mut Depot) -> anyhow::Result<String> {
        let login_req = request.parse_json::<LoginReq>().await?;
        if login_req.user_name.is_none() || login_req.password.is_none() || login_req.org_id.is_none() {
            return Err(anyhow::anyhow!(" params is none"));
        }

        let mut users =
            SysUser::query_login_user(DB.get().unwrap(), login_req.user_name.unwrap(), login_req.org_id.unwrap()).await?;
        if users.len() != 1 {
            return Err(anyhow::anyhow!("user or password not found "));
        }
        let user = users.pop().ok_or(anyhow::anyhow!("user error"))?;

        let roles = DB.get().unwrap().query_decode::<Vec<SysRole>>("select a.* from sys_role a left join sys_user_role b on a.role_id = b.role_id where user_id = ?", vec![Value::I64(user.user_id.unwrap())]).await?;

        if user.password.unwrap().eq(&login_req.password.unwrap()) {
            let secret = &CONFIG.server.token.secret;

            let roles_ids = roles.iter().map(|f| f.role_id.unwrap()).collect::<Vec<i64>>();
            let token = jsonwebtoken::encode(&Header::default(), &Claims::new(Some(1), user.user_id, Some(roles_ids)), &EncodingKey::from_secret(secret.as_bytes()))?;
            return Ok(token);
        }
        Err(anyhow::anyhow!("user or password is error"))
    }

    pub async fn logout(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        Ok(())
    }
}
