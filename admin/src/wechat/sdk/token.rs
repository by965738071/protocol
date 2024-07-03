//! copyright © ecdata.cn 2021 - present
//! 接口凭证管理，直接使用文件进行管理
//! created by shaipe 20211012

use serde::{Deserialize, Serialize};

use crate::config::app_config::CONFIG;
use crate::wechat::sdk::request::HttpClient;
use crate::wechat::sdk::url::{ACCESS_TOKEN_BASE_URL, CODE2SESSION};

/// Token信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AccessToken {
    pub errcode: Option<i32>,
    pub errmsg: Option<String>,
    pub access_token: Option<String>,
    pub create_time: Option<u64>,
    pub expires_in: Option<i64>,
    pub success: bool,
}

impl AccessToken {
    /// 获取微信授权的accessToken
    pub async fn get_access_token() -> anyhow::Result<AccessToken> {
        let app_id = &CONFIG.wechat_config.app_id;
        let secret = &CONFIG.wechat_config.secret;
        // 组装请求地址
        #[derive(Serialize, Deserialize)]
        struct AccessTokenRequest<'a> {
            grant_type: Option<&'a str>,
            app_id: Option<&'a str>,
            secret: Option<&'a str>,
        }
        let body = AccessTokenRequest {
            grant_type: Some("client_credential"),
            app_id: Some(app_id),
            secret: Some(secret),
        };
        let http_client = HttpClient::builder()?;
        let mut access_token = http_client.post_entry::<AccessTokenRequest, AccessToken>(&ACCESS_TOKEN_BASE_URL, &body).await?;
        if let Some(err_code) = access_token.errcode {
            if err_code != 0 {
                access_token.success = false;
            }
        }
        Ok(access_token)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionKey {
    session_key: Option<String>,
    unionid: Option<String>,
    errmsg: Option<String>,
    openid: Option<String>,
    errcode: Option<i32>,
}
pub async fn get_session_key(code: String) -> anyhow::Result<SessionKey> {
    let client = HttpClient::builder()?;
    let app_id = &CONFIG.wechat_config.app_id;
    let secret = &CONFIG.wechat_config.secret;
    let url = format!("{}?appid={}&secret={}&js_code={}&grant_type=authorization_code", CODE2SESSION, app_id, secret, code);
    let result = client.get(CODE2SESSION).await?;
    let session_key = serde_json::from_str::<SessionKey>(&result)?;
    Ok(session_key)
}

pub async fn user_info(open_id: String, session_key: String, signature: String, raw_data: String, encrypt_data: String, iv: String) {
    todo!()
}