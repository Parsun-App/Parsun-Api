use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::platform::auth::authorization::infrastructure::web::{
    current_access_controller, permission_catalog_controller,
};

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.get("/auth/access", current_access_controller::current);
            route.get("/permissions/catalog", permission_catalog_controller::catalog);
    });
}
