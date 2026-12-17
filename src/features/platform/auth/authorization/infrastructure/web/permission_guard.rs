use laravel::http::{Next, Request, Response};

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::token::infrastructure::config::jwt_token_service::decode_access_token;
use crate::shared::infrastructure::i18n;

#[derive(Debug, Clone, Copy)]
pub struct RoutePermission {
    pub method: &'static str,
    pub path: &'static str,
    pub permission: Option<&'static str>,
}

impl RoutePermission {
    pub const fn new(method: &'static str, path: &'static str, permission: Option<&'static str>) -> Self {
        Self { method, path, permission }
    }
}

pub async fn enforce(
    routes: &[RoutePermission],
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let method = request.method().as_str();
    if method == "OPTIONS" {
        return Ok(next.run(request).await);
    }
    let path = request.path();
    if path.starts_with("/api/portal/") {
        return Ok(next.run(request).await);
    }
    let Some(required) = required_permission(routes, method, path) else {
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

fn required_permission(
    routes: &[RoutePermission],
    method: &str,
    path: &str,
) -> Option<Option<&'static str>> {
    let segments: Vec<&str> = path.split('/').filter(|segment| !segment.is_empty()).collect();
    let mut best: Option<(usize, Option<&'static str>)> = None;
    for route in routes {
        if route.method != method {
            continue;
        }
        let pattern_segments: Vec<&str> = route
            .path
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
        if !matches {
            continue;
        }
        let specificity = pattern_segments
            .iter()
            .filter(|pattern| **pattern != "*")
            .count();
        if best.is_none_or(|(current, _)| specificity > current) {
            best = Some((specificity, route.permission));
        }
    }
    best.map(|(_, permission)| permission)
}
