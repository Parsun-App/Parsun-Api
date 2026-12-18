use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::partners::customers::profile::infrastructure::web::customer_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.post("/customers", customer_controller::create);
        route.get("/customers", customer_controller::list);
        route.get("/customers/picker", customer_controller::picker);
        route.get("/customers/{id}", customer_controller::get);
        route.put("/customers/{id}", customer_controller::update);
        route.put(
            "/customers/{id}/portal-password",
            customer_controller::change_portal_password,
        );
        route.delete("/customers/{id}", customer_controller::delete);
    });
}
