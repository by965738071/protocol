use chrono::Local;
use jsonwebtoken::{DecodingKey, Validation};
use salvo::{Depot, FlowCtrl, handler, Request, Response};
use salvo::http::StatusCode;
use salvo::writing::Json;
use serde::{Deserialize, Serialize};

use common::appconfig::CONFIG;

use crate::config::api_response::ApiResult;
use crate::vo::sys_menu_vo::MenuVo;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Claims {
    pub org_id: Option<i64>,
    pub user_id: Option<i64>,
    pub role: Option<i64>,
    pub menus: Option<Vec<MenuVo>>,
    pub exp: Option<i64>,
}

impl Claims {
    pub fn new(org_id: Option<i64>, user_id: Option<i64>, role: Option<i64>, menus: Option<Vec<MenuVo>>) -> Self {
        let exp = Local::now().timestamp() + CONFIG.server.token.expire * 60;
        Claims {
            org_id,
            user_id,
            role,
            menus,
            exp: Some(exp),
        }
    }
}

/// panic error handler
#[handler]
pub async fn catcher_error(request: &mut Request, res: &mut Response, depot: &mut Depot, ctrl: &mut FlowCtrl) {
    let url = request.uri().path_and_query();
    let user = depot.get::<Claims>("claims");
    tracing::error!("error: url = {:?}, user = {:?} ",url, user);
    if let Some(status_code) = res.status_code {
        match status_code {
            StatusCode::NOT_FOUND => {
                ctrl.skip_rest();
                res.status_code = Some(StatusCode::NOT_FOUND);
                res.render(Json(ApiResult::<()> {
                    code: 404,
                    data: None,
                    msg: "Resource Not Found".to_string(),
                }));
            }
            StatusCode::INTERNAL_SERVER_ERROR => {
                ctrl.skip_rest();
                tracing::info!("interlanl server error => {:#?}", res.to_string());
                res.status_code = Some(StatusCode::INTERNAL_SERVER_ERROR);
                res.render(Json(ApiResult::<()> {
                    code: 500,
                    data: None,
                    msg: "Internal Server Error".to_string(),
                }));
            }
            StatusCode::BAD_REQUEST => {
                ctrl.skip_rest();
                tracing::info!("bad_request => {:#?}", res.to_string());
                res.status_code(StatusCode::BAD_REQUEST);
                res.render(Json(ApiResult::<()> {
                    code: 400,
                    data: None,
                    msg: "Bad Request".to_string(),
                }));
            }
            _ => {
                ctrl.skip_rest();
                tracing::info!("error => {:#?}", res.to_string());
                res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                res.render(Json(ApiResult::<()> {
                    code: 500,
                    data: None,
                    msg: "Server Error".to_string(),
                }));
            }
        }
    }
}

/// auth handler
#[handler]
pub async fn claims_auth_handler(
    request: &mut Request,
    response: &mut Response,
    depot: &mut Depot,
    ctrl: &mut FlowCtrl,
) {
    let token = request.headers().get("authorization");

    if let Some(header_value) = token {
        let token_string = header_value.to_str().unwrap().replace("Bearer ", "");
        if token_string.is_empty() {
            ctrl.skip_rest();
            response.status_code = Some(StatusCode::UNAUTHORIZED);
            response.render(Json(ApiResult::<()> {
                code: 401,
                data: None,
                msg: "not token".to_string(),
            }))
        } else {
            let secret = &CONFIG.server.token.secret;
            let result = jsonwebtoken::decode::<Claims>(
                &token_string,
                &DecodingKey::from_secret(secret.as_bytes()),
                &Validation::default(),
            );
            match result {
                Ok(claims_data) => {
                    depot.insert("claims", claims_data.claims);
                    ctrl.call_next(request, depot, response).await;
                }
                Err(e) => {
                    ctrl.skip_rest();
                    response.status_code = Some(StatusCode::UNAUTHORIZED);
                    response.render(Json(ApiResult::<()> {
                        code: 401,
                        data: None,
                        msg: e.to_string(),
                    }))
                }
            }
        }
    } else {
        ctrl.skip_rest();
        response.status_code = Some(StatusCode::UNAUTHORIZED);
        response.render(Json(ApiResult::<()> {
            code: 401,
            data: None,
            msg: "no authorize".to_string(),
        }))
    }
}

/// permission handler
pub async fn handler_permission(request: &mut Request, depot: &mut Depot, response: &mut Response, ctrl: &mut FlowCtrl) {
    let request_url = request.uri().path();
}