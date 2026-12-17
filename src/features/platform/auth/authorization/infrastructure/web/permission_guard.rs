use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::token::infrastructure::config::jwt_token_service::decode_access_token;
use crate::shared::infrastructure::i18n;

use super::route_permissions::ROUTES;

pub struct RequireRoutePermission;

impl Middleware for RequireRoutePermission {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let method = request.method().as_str();
        if method == "OPTIONS" {
            return Ok(next.run(request).await);
        }
        let path = request.path();
        if path.starts_with("/api/portal/") {
            return Ok(next.run(request).await);
        }
        let Some(required) = required_permission(method, path) else {
            let message = i18n::text("errors.forbidden");
            return Err(i18n::http_error(403, message));
        };
        let Some(code) = required else {
            return Ok(next.run(request).await);
        };
        let Some(token) = request.bearer_token() else {
            let message = i18n::text("auth.authentication_required");
            return Err(i18n::http_error(401, message));
        };
        let Ok(user) = decode_access_token(token) else {
            let message = i18n::text("auth.authentication_required");
            return Err(i18n::http_error(401, message));
        };
        if access_service::require_code(user.id, code).await.is_err() {
            let message = i18n::text("errors.forbidden");
            return Err(i18n::http_error(403, message));
        }
        Ok(next.run(request).await)
    }
}


fn required_permission(method: &str, path: &str) -> Option<Option<&'static str>> {
    let segments: Vec<&str> = path.split('/').filter(|segment| !segment.is_empty()).collect();
    for (route_method, pattern, code) in ROUTES {
        if *route_method != method {
            continue;
        }
        let pattern_segments: Vec<&str> = pattern
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();
        if pattern_segments.len() != segments.len() {
            continue;
        }
        let matches = pattern_segments
            .iter()
            .zip(&segments)
            .all(|(pattern, segment)| *pattern == "*" || pattern == segment);
        if matches {
            return Some(*code);
        }
    }
    None
}
