use axum::error_handling::HandleErrorLayer;
use axum::http::{Method, Response, Uri};
use axum::routing::post;
use axum::BoxError;
use common::appconfig::CONFIG;

use jsonwebtoken::{DecodingKey, Validation};

use serde::{Deserialize, Serialize};

use tower_http::services::ServeDir;

use std::any::Any;
use std::pin::Pin;
use std::{fmt::Debug, time::Duration};
use tower::ServiceBuilder;

use tower_http::catch_panic::CatchPanicLayer;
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
    response::IntoResponse,
    routing::get,
    Router,
};

use crate::model::user::user_control::UserControl;

pub async fn build_router() -> Router {
    let env = std::env::current_dir().unwrap();
    println!("{}", env.as_path().to_str().unwrap());
    let path = format!("{}\\egui-ui", &env.as_path().to_str().unwrap());
    println!("path = {:?}", path);
    Router::new()
        .nest_service("/file", ServeDir::new(path))
        .route("/", get("hello"))
        .route("/login", post(UserControl::login))
        .route("/add_user", post(UserControl::add_user))
        .route("/find_page", post(UserControl::find_page))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(
                    tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::TRACE),
                )
                .on_response(
                    tower_http::trace::DefaultOnResponse::new().level(tracing::Level::TRACE),
                ),
        )
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::new(Duration::new(1, 0)))
        .layer(SetRequestIdLayer::new(
            HeaderName::from_static("x-request-id"),
            MakeRequestUuid,
        ))
        .layer(CorsLayer::permissive())
        .layer(AsyncRequireAuthorizationLayer::new(MyAuth))
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(error_handler))
                .timeout(Duration::from_secs(10)),
        )
        .layer(CatchPanicLayer::custom(panic_handler))
}

async fn error_handler(method: Method, uri: Uri, error: BoxError) -> impl IntoResponse {
    tracing::error!(" method:{} ,uri:{} ,server error: {:?}", method, uri, error);
    let response: ApiResponse<()> = ApiResponse::error(error.to_string());
    response
}

fn panic_handler(err: Box<dyn Any + Send + 'static>) -> Response<Body> {
    let details = if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = err.downcast_ref::<&str>() {
        s.to_string()
    } else {
        "Unknown panic message".to_string()
    };

    let body = serde_json::json!({
        "error": {
            "kind": "panic",
            "details": details,
        }
    });
    let body = serde_json::to_string(&body).unwrap();

    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .header(header::CONTENT_TYPE, "application/json;charset=utf8")
        .body(Body::new(body))
        .unwrap()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub user: User,
    pub roles: Option<Vec<Role>>,
    pub exp: Option<usize>,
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
            let secret = &CONFIG.server.token.secret;
            let url_path = request.uri().path();
            if url_path.eq("/login") || url_path.eq("/") || url_path.starts_with("/file") {
                return Ok(request);
            }
            let token = request
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|it| it.to_str().ok())
                .and_then(|it| it.strip_prefix("Bearer "))
                .unwrap_or("");

            //decode token
            let token_data = jsonwebtoken::decode::<Claims>(
                token,
                &DecodingKey::from_secret(secret.as_bytes()),
                &Validation::default(),
            );

            match token_data {
                Ok(cliams) => {
                    request.extensions_mut().insert(cliams.claims);
                    Ok(request)
                }
                Err(err) => {
                    let api_response: ApiResponse<()> =
                        ApiResponse::error_code(err.to_string(), StatusCode::UNAUTHORIZED.as_u16());
                    let json = serde_json::to_string(&api_response);
                    let unauthorized_response = Response::builder()
                        .header(header::CONTENT_TYPE, "application/json;charset=utf8")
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
    fn into_response(self) -> axum::response::Response {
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

impl<T: Serialize> From<Result<T, ApiError>> for ApiResponse<T> {
    fn from(value: Result<T, ApiError>) -> Self {
        match value {
            Ok(t) => ApiResponse::success(Some(t), Some("success".to_string())),
            Err(e) => ApiResponse::error(e.0.to_string()),
        }
    }
}

impl<T: Serialize> From<anyhow::Result<T>> for ApiResponse<T> {
    fn from(value: anyhow::Result<T>) -> Self {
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

impl<T: Debug> std::fmt::Display for ApiResponse<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "data:{:?},code:{:?},msg:{:?}",
            self.data, self.code, self.msg
        )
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

pub struct ApiError(pub anyhow::Error);

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let resposne = ApiResponse {
            code: Some(400),
            data: Some(()),
            msg: Some(self.0.to_string()),
        };

        Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .header(
                header::CONTENT_TYPE,
                header::HeaderValue::from_static("application/json;charset=utf8"),
            )
            .body(Body::new(serde_json::to_string(&resposne).unwrap()))
            .unwrap()
    }
}

impl<E> From<E> for ApiError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
