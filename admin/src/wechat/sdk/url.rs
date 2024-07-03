///获取access_token
pub const ACCESS_TOKEN_BASE_URL: &str = "https://api.weixin.qq.com/cgi-bin/token?";
/// 获取session_key
pub const CODE2SESSION: &str = "https://api.weixin.qq.com/sns/jscode2session";
///获取用户手机号
pub const GET_USER_PHONE: &str = "https://api.weixin.qq.com/wxa/business/getuserphonenumber?access_token=ACCESS_TOKEN";
pub const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/70.0.3534.4 Safari/537.36";
