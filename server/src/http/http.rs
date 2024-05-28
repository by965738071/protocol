use jsonwebtoken::{DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::{fmt::Debug, time::Duration};
use tower::ServiceBuilder;
use tower_http::{
    auth::AsyncRequireAuthorizationLayer,
    compression::CompressionLayer,
    cors::CorsLayer,
    request_id::{MakeRequestUuid, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use futures::Future;
use tower_http::auth::AsyncAuthorizeRequest;

use crate::model::{role::role_model::Role, user::user_model::User};

use axum::{
    body::Body,
    http::{header, HeaderName, HeaderValue, Request, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};

use crate::model::hello;
use crate::model::user::user_control::UserControl;

pub async fn build_router() -> Router {
    Router::new()
        //.nest_service("/file", service)
        .route("/", get(hello))
        .route("/test", get(UserControl::testdb))
        .route("/login", get(UserControl::login))
        .layer(
            ServiceBuilder::new()
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(
                            tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::INFO),
                        )
                        .on_response(
                            tower_http::trace::DefaultOnResponse::new().level(tracing::Level::INFO),
                        ),
                )
                .layer(CompressionLayer::new())
                .layer(TimeoutLayer::new(Duration::new(0, 200000)))
                .layer(SetRequestIdLayer::new(
                    HeaderName::from_static("x-request-id"),
                    MakeRequestUuid,
                ))
                .layer(CorsLayer::permissive())
                .layer(AsyncRequireAuthorizationLayer::new(
                    |request: Request<Body>| async move {
                        let url = request.uri().to_string();
                        if url.eq("/login") || url.eq("/") {
                            Ok(request)
                        } else {
                            let unauthorized_response = Response::builder()
                                .status(StatusCode::UNAUTHORIZED)
                                .body(Body::empty())
                                .unwrap();
                            Err(unauthorized_response)
                        }
                    },
                ))
                //.layer(AsyncRequireAuthorizationLayer::new(MyAuth)),
        )
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    user: User,
    roles: Vec<Role>,
    exp: i64,
}

/**
 * 权限认证
 */
#[derive(Clone)]
pub struct MyAuth;

impl<B> AsyncAuthorizeRequest<B> for MyAuth
where
    B: Send + 'static,
{
    type RequestBody = B;
    type ResponseBody = Body;
    type Future = Pin<
        Box<dyn Future<Output = Result<Request<B>, Response<Self::ResponseBody>>> + Send + 'static>,
    >;

    fn authorize(&mut self, mut request: Request<B>) -> Self::Future {
        Box::pin(async move {
            println!("request uri = {}", &request.uri().to_string());
            let token = request
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|it| it.to_str().ok())
                .and_then(|it| it.strip_prefix("Bearer "))
                .unwrap_or("");

            //decode token
            let token_data = jsonwebtoken::decode::<Claims>(
                token,
                &DecodingKey::from_secret(b"secret"),
                &Validation::default(),
            );

            match token_data {
                Ok(cliams) => {
                    request.extensions_mut().insert(cliams);
                    Ok(request)
                }
                Err(err) => {
                    let api_response: ApiResponse<()> =
                        ApiResponse::error_code(err.to_string(), StatusCode::UNAUTHORIZED.as_u16());
                    let json = serde_json::to_string(&api_response);
                    let unauthorized_response = Response::builder()
                        .header("content-type", "application/json;charset=utf8")
                        .status(StatusCode::UNAUTHORIZED)
                        .body(Body::new(json.unwrap()))
                        .unwrap();
                    Err(unauthorized_response)
                }
            }
        })
    }
}

/**
 * 统一返回ApiResponse
 */

#[derive(Debug, Serialize, Default)]
pub struct ApiResponse<T> {
    pub code: Option<u16>,
    pub data: Option<T>,
    pub msg: Option<String>,
}

impl<T> IntoResponse for ApiResponse<T>
where
    T: Serialize + Send + Sync + Debug + 'static,
{
    fn into_response(self) -> Response {
        let data = Self {
            code: self.code,
            data: self.data,
            msg: self.msg,
        };
        match serde_json::to_string(&data) {
            Ok(v) => Response::builder()
                .status(StatusCode::OK)
                .header(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("application/json;charset=UTF8"),
                )
                .body(Body::from(v))
                .unwrap(),
            Err(e) => Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("application/json;charset=UTF8"),
                )
                .body(Body::from(e.to_string()))
                .unwrap(),
        }
    }
}

impl<T: Serialize> From<Result<T, Box<dyn std::error::Error>>> for ApiResponse<T> {
    fn from(value: Result<T, Box<dyn std::error::Error>>) -> Self {
        match value {
            Ok(t) => ApiResponse::success(Some(t), Some("success".to_string())),
            Err(e) => ApiResponse::error(e.to_string()),
        }
    }
}

impl<T: Serialize> From<Result<T, ormlite::Error>> for ApiResponse<T> {
    fn from(value: Result<T, ormlite::Error>) -> Self {
        match value {
            Ok(t) => ApiResponse::success(Some(t), Some("success".to_string())),
            Err(e) => ApiResponse::error(e.to_string()),
        }
    }
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: Option<T>, msg: Option<String>) -> Self {
        Self {
            code: Some(200),
            data,
            msg,
        }
    }
    pub fn error(err: String) -> Self {
        Self {
            code: Some(500),
            data: None,
            msg: Some(err.to_string()),
        }
    }
    pub fn error_code(err: String, code: u16) -> Self {
        Self {
            code: Some(code),
            data: None,
            msg: Some(err.to_string()),
        }
    }
}
