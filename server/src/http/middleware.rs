use std::pin::Pin;

use axum::{
    body::Body,
    extract::Request,
    http::{header, Response, StatusCode},
};
use futures::Future;
use jsonwebtoken::{DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use tower_http::auth::AsyncAuthorizeRequest;

use crate::model::{role::role_model::Role, user::user_model::User};

#[derive(Clone, Copy)]
pub struct MyAuth;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    user: User,
    roles: Vec<Role>,
    exp: i64,
}
#[axum::async_trait]
impl<B> AsyncAuthorizeRequest<B> for MyAuth
where
    B: Send + 'static,
{
    type RequestBody = B;
    type ResponseBody = Body;
    type Future = Pin<Box<dyn Future<Output = Result<Request<B>, Response<Self::ResponseBody>>>>>;

    async fn authorize(&mut self, mut request: Request<B>) -> Result<Request<B>, Response<Self::ResponseBody>> {
        // Box::pin(async move {
            let token = request
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|it| it.to_str().ok())
                .and_then(|it| it.strip_prefix("Bearer "))
                .map(|it| it)
                .unwrap_or("");

            //decode token
            let claims_result = jsonwebtoken::decode::<Claims>(
                token,
                &DecodingKey::from_secret(b"bearer"),
                &Validation::default(),
            );
            if let Ok(claims) = claims_result {
                request.extensions_mut().insert(claims.claims);
                Ok(request)
            } else {
                return Err(Response::builder()
                    .status(StatusCode::UNAUTHORIZED)
                    .body(Body::empty())
                    .unwrap());
            }
        // })
    }
}
