use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::finance::treasury::payment_methods::infrastructure::web::payment_method_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.post("/payment-methods", payment_method_controller::create);
            route.get("/payment-methods", payment_method_controller::list);
            route.get("/payment-methods/{id}", payment_method_controller::get_by_id);
            route.put("/payment-methods/{id}", payment_method_controller::update);
            route.patch("/payment-methods/{id}/toggle", payment_method_controller::toggle);
            route.delete("/payment-methods/{id}", payment_method_controller::delete);
    });
}
