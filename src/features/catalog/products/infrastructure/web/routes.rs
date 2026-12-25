use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::catalog::products::infrastructure::web::product_controller;
use crate::features::catalog::products::reporting::infrastructure::web::commercial_catalog_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.post("/products", product_controller::create);
        route.get("/products", product_controller::list_products);
        route.get("/products/low-stock", product_controller::low_stock);
        route.get("/products/by-code", product_controller::get_by_code);
        route.get("/products/{id}", product_controller::get);
        route.put("/products/{id}", product_controller::update);
        route.delete("/products/{id}", product_controller::delete);
        route.get("/products/{id}/stock", product_controller::get_stock);
        route.post("/products/{id}/photo", product_controller::upload_photo);
        route.delete("/products/{id}/photo", product_controller::remove_photo);
        commercial_catalog_controller::protected_routes(route);
    });
}
