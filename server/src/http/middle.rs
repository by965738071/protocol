use serde::{Serialize,Deserialize};

/**
 * 统一返回ApiResponse
 */

#[derive(Debug, Serialize, Default)]
pub struct ApiResponse<T> {
    pub code: Option<u16>,
    pub data: Option<T>,
    pub msg: Option<String>,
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
