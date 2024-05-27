use std::pin::Pin;
use tower_http;
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};

use futures::Future;
use jsonwebtoken::{DecodingKey, Validation};
use serde::{Deserialize, Serialize};

use crate::model::{role::role_model::Role, user::user_model::User};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    user: User,
    exp: i64,
    roles: Vec<Role>,
}

impl<S> FromRequestParts<S> for Claims {
    type Rejection = ();

    fn from_request_parts<'a, 'b, 'c>(
        parts: &'a mut Parts,
        state: &'b S,
    ) -> Pin<Box<dyn Future<Output = Result<Self, Self::Rejection>> + Send + 'c>>
    where
        'a: 'c,
        'b: 'c,
        Self: 'c,
    {
        let authorization = parts.headers.get(header::AUTHORIZATION);

        if let Some(token) = authorization {
            if let Ok(token_str) = token.to_str() {
                if let Ok(claims) = jsonwebtoken::decode::<Claims>(
                    token_str,
                    &DecodingKey::from_secret("1234".as_bytes()),
                    &Validation::default(),
                ) {
                     
                }
            } else {
                todo!()
            }

            todo!()
        } else {
            todo!()
        }
    }
}
