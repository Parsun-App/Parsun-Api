use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::role_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.get("/roles", role_controller::list);
            route.get("/roles/options", role_controller::options);
            route.post("/roles", role_controller::create);
            route.get("/roles/{id}", role_controller::find);
            route.put("/roles/{id}", role_controller::update);
            route.delete("/roles/{id}", role_controller::delete);
    });
}
