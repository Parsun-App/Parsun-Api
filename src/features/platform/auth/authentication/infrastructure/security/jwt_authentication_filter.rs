use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::http::Request;

use crate::features::platform::auth::authentication::domain::entity::JwtUser;
use crate::features::platform::auth::token::infrastructure::config::jwt_token_service::decode_access_token;

pub struct JwtGuard;

#[singleton]
async fn jwt_guard() -> laravel::Result<JwtGuard> {
    Ok(JwtGuard)
}

impl RequestGuard for JwtGuard {
    type User = JwtUser;

    async fn user(&self, request: &Request) -> laravel::Result<Option<JwtUser>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };
        Ok(decode_access_token(token).ok())
    }
}
