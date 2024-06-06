use salvo::{async_trait, Depot, Request, Response, Writer};
use serde::Serialize;

pub type ApiResponse<T> = Result<T, anyhow::Error>;

/**
 * 统一返回ApiResponse
 */
#[derive(Debug, Serialize, Default)]
pub struct ApiResult<T> {
    pub code: Option<u16>,
    pub data: Option<T>,
    pub msg: Option<String>,
}

#[async_trait]
impl<T: Sync + Send + Sized + Serialize> Writer for ApiResult<T> {
    async fn write(mut self, _req: &mut Request, depot: &mut Depot, res: &mut Response) {
        res.render(self);
    }
}

impl<T: Serialize> From<Result<T, ApiError>> for ApiResult<T> {
    fn from(value: Result<T, ApiError>) -> Self {
        match value {
            Ok(t) => ApiResult::success(Some(t), Some("success".to_string())),
            Err(e) => ApiResult::error(e.0.to_string()),
        }
    }
}

impl<T: Serialize> From<anyhow::Result<T>> for ApiResult<T> {
    fn from(value: anyhow::Result<T>) -> Self {
        match value {
            Ok(t) => ApiResult::success(Some(t), Some("success".to_string())),
            Err(e) => ApiResult::error(e.to_string()),
        }
    }
}

impl<T: std::fmt::Debug> std::fmt::Display for ApiResult<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "data:{:?},code:{:?},msg:{:?}",
            self.data, self.code, self.msg
        )
    }
}

impl<T: Serialize> ApiResult<T> {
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

pub struct ApiError(pub anyhow::Error);

impl<E> From<E> for ApiError
    where
        E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
