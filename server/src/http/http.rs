use serde::Serialize;
use std::{fmt::Debug, sync::Arc};
use tower::{Layer, Service, ServiceBuilder};
use tower_http::{
    auth::{AsyncRequireAuthorization, AsyncRequireAuthorizationLayer},
    cors::CorsLayer,
    trace::TraceLayer,
};

use axum::{
    body::Body,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};

use crate::model::hello;
use crate::model::user::user_control::UserControl;

use super::middleware::MyAuth;

pub async fn build_router() -> Router {
    let cors = CorsLayer::permissive();
    Router::new()
        .layer(cors)
        .route("/", get(hello))
        .route("/test", get(UserControl::testdb))
        .layer(auth_middleware())
        .layer(logger())
}

pub fn auth_middleware(
) -> tower::layer::util::Stack<AsyncRequireAuthorizationLayer<MyAuth>, tower::layer::util::Identity>
{
    let middleware: tower::layer::util::Stack<
        AsyncRequireAuthorizationLayer<MyAuth>,
        tower::layer::util::Identity,
    > = ServiceBuilder::new()
        .layer(AsyncRequireAuthorizationLayer::new(MyAuth))
        .into_inner();

    return middleware;
}

pub fn logger(
) -> TraceLayer<tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>>
{
    let trace_layer: TraceLayer<
        tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>,
    > = TraceLayer::new_for_http()
        .make_span_with(tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::INFO))
        .on_response(tower_http::trace::DefaultOnResponse::new().level(tracing::Level::INFO));

    trace_layer
}

/// 数据统一返回格式
#[derive(Debug, Serialize, Default)]
pub struct ApiResponse<T> {
    pub code: Option<i32>,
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
}
