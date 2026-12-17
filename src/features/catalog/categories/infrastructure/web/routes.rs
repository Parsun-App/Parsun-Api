use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::catalog::categories::infrastructure::web::category_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.post("/categories", category_controller::create);
            route.get("/categories", category_controller::get_all);
            route.get("/categories/{id}", category_controller::get_by_id);
            route.put("/categories/{id}", category_controller::update);
            route.delete("/categories/{id}", category_controller::delete);
    });
}
