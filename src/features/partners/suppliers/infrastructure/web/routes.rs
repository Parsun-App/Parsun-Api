use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::supplier_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.post("/suppliers", supplier_controller::create);
            route.get("/suppliers", supplier_controller::list);
            route.get("/suppliers/{id}", supplier_controller::get);
            route.put("/suppliers/{id}", supplier_controller::update);
            route.delete("/suppliers/{id}", supplier_controller::delete);
    });
}
