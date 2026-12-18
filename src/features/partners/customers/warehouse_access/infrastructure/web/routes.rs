use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::partners::customers::warehouse_access::infrastructure::web::customer_warehouse_access_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.get(
            "/customers/{customerId}/warehouses",
            customer_warehouse_access_controller::list_warehouses,
        );
        route.post(
            "/customers/{customerId}/warehouses/{warehouseId}",
            customer_warehouse_access_controller::grant_access,
        );
        route.delete(
            "/customers/{customerId}/warehouses/{warehouseId}",
            customer_warehouse_access_controller::revoke_access,
        );
    });
}
