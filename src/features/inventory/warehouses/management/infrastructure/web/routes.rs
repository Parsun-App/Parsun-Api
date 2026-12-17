use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::Router;

use crate::features::inventory::warehouses::management::infrastructure::web::warehouse_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.post("/warehouses", warehouse_controller::create);
            route.get("/warehouses", warehouse_controller::list);
            route.get("/warehouses/options", warehouse_controller::options);
            route.get("/warehouses/{id}", warehouse_controller::get);
            route.put("/warehouses/{id}", warehouse_controller::update);
            route.delete("/warehouses/{id}", warehouse_controller::delete);
    });
}
