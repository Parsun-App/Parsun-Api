use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::Router;

use crate::features::inventory::warehouses::reporting::infrastructure::web::{
    movements_report_controller, stock_report_controller,
};
use crate::features::inventory::warehouses::stock::infrastructure::web::{
    product_minimum_stock_controller, stock_movement_controller, stock_overview_controller, warehouse_stock_controller,
};

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.get("/warehouses/stock", stock_overview_controller::get_stock);
        route.get("/warehouses/movements", stock_movement_controller::get_global_movements);
        route.get(
            "/warehouses/{warehouseId}/movements",
            stock_movement_controller::get_movements,
        );
        route.get("/warehouses/{warehouseId}/stock", warehouse_stock_controller::get_stock);
        route.post(
            "/warehouses/{warehouseId}/stock/entry",
            warehouse_stock_controller::entry,
        );
        route.post("/warehouses/{warehouseId}/stock/exit", warehouse_stock_controller::exit);
        route.post(
            "/warehouses/{warehouseId}/stock/adjustment",
            warehouse_stock_controller::adjustment,
        );
        route.post(
            "/warehouses/{warehouseId}/stock/transfer",
            warehouse_stock_controller::transfer,
        );
        route.put(
            "/products/{productId}/stock/minimums",
            product_minimum_stock_controller::update,
        );
        stock_report_controller::protected_routes(route);
        movements_report_controller::protected_routes(route);
    });
}
