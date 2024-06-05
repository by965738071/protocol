use common::{appconfig::CONFIG, dbconfig::DB};
use jsonwebtoken::{EncodingKey, Header};
use salvo::Request;

use crate::{config::claims::Claims, entity::sys_user::SysUser, vo::login_vo::LoginReq};

pub struct LoginService {}

impl LoginService {
    pub async fn login(request: &mut Request) -> anyhow::Result<String> {
        let login_req = request.parse_json::<LoginReq>().await?;
        if login_req.user_name.is_none() || login_req.password.is_none() {
            return Err(anyhow::anyhow!("user_name or password is none"));
        }

        let mut  users =
            SysUser::select_by_column(DB.get().unwrap(), "user_name", login_req.user_name).await?;
        if users.len() != 1 {
            return Err(anyhow::anyhow!("user error"));
        }
        let  user = users.pop().ok_or(anyhow::anyhow!("user error"))?;
        //TODO query user roles and menus;
        let role = todo!();
        let menus = Vec::new();

        if user.password.unwrap().eq(&login_req.password.unwrap()) {
            // generate jwt token
            let secret = CONFIG.server.token.secret;
            let token = jsonwebtoken::encode(
                &Header::default(),
                &Claims::new(user.user_id.unwrap(), role, menus),
                &EncodingKey::from_secret(secret.as_bytes()),
            )?;
            return Ok(token);
        }
        return Err(anyhow::anyhow!("user or password is error"));
    }

    pub async fn logout(request: &mut Request) -> anyhow::Result<()> {
        Ok(())
    }
}
