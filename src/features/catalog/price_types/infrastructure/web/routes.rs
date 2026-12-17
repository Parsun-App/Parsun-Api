use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::catalog::price_types::infrastructure::web::price_type_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.post("/price-types", price_type_controller::create);
            route.put("/price-types/{id}", price_type_controller::update);
            route.delete("/price-types/{id}", price_type_controller::delete);
            route.get("/price-types/{id}", price_type_controller::get_by_id);
            route.get("/price-types", price_type_controller::list_all);
    });
}
