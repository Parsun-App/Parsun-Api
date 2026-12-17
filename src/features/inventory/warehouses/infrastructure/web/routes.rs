use laravel::prelude::Router;

use crate::features::inventory::warehouses::management::infrastructure::web::warehouse_controller;
use crate::features::inventory::warehouses::reporting::infrastructure::web::{catalog_report_controller, movements_report_controller, stock_report_controller};
use crate::features::inventory::warehouses::stock::infrastructure::web::{product_minimum_stock_controller, stock_movement_controller, stock_overview_controller, warehouse_stock_controller};

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.post("/warehouses", warehouse_controller::create);
    route.get("/warehouses", warehouse_controller::list);
    route.get("/warehouses/options", warehouse_controller::options);
    route.get("/warehouses/stock", stock_overview_controller::get_stock);
    route.get("/warehouses/movements", stock_movement_controller::get_global_movements);
    route.get("/warehouses/{warehouseId}/movements", stock_movement_controller::get_movements);
    route.get("/warehouses/{warehouseId}/stock", warehouse_stock_controller::get_stock);
    route.post("/warehouses/{warehouseId}/stock/entry", warehouse_stock_controller::entry);
    route.post("/warehouses/{warehouseId}/stock/exit", warehouse_stock_controller::exit);
    route.post("/warehouses/{warehouseId}/stock/adjustment", warehouse_stock_controller::adjustment);
    route.post("/warehouses/{warehouseId}/stock/transfer", warehouse_stock_controller::transfer);
    route.get("/warehouses/{id}", warehouse_controller::get);
    route.put("/warehouses/{id}", warehouse_controller::update);
    route.delete("/warehouses/{id}", warehouse_controller::delete);
    route.put("/products/{productId}/stock/minimums", product_minimum_stock_controller::update);
    route.get("/reports/inventory/catalog", catalog_report_controller::get_catalog);
    route.get("/reports/inventory/catalog/pdf", catalog_report_controller::get_catalog_pdf);
    route.get("/reports/inventory/catalog/excel", catalog_report_controller::get_catalog_excel);
    route.get("/reports/inventory/stock/pdf", stock_report_controller::get_stock_pdf);
    route.get("/reports/inventory/stock/excel", stock_report_controller::get_stock_excel);
    route.get("/reports/inventory/movements/pdf", movements_report_controller::get_movements_pdf);
    route.get("/reports/inventory/movements/excel", movements_report_controller::get_movements_excel);
}
