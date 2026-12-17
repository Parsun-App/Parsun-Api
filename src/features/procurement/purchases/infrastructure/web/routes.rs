use laravel::prelude::*;

use crate::features::procurement::purchases::infrastructure::web::purchase_controller;
use crate::features::procurement::purchases::reporting::infrastructure::web::purchase_inventory_report_controller;
use crate::features::procurement::purchases::reporting::infrastructure::web::purchases_report_controller;
use crate::features::procurement::purchases::infrastructure::web::purchase_return_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.post("/purchases", purchase_controller::create);
    route.get("/purchases", purchase_controller::list);
    route.get("/purchases/products", purchase_controller::products);
    route.get("/purchases/{id}", purchase_controller::get);
    route.put("/purchases/{id}", purchase_controller::update);
    route.put("/purchases/{id}/fabricate", purchase_controller::fabricate);
    route.put("/purchases/{id}/send", purchase_controller::send);
    route.put("/purchases/{id}/receive", purchase_controller::receive);
    route.put("/purchases/{id}/confirm", purchase_controller::confirm);
    route.put("/purchases/{id}/cancel", purchase_controller::cancel);
    route.delete("/purchases/{id}", purchase_controller::delete);

    route.post("/purchases/{purchaseId}/returns", purchase_return_controller::create);
    route.get("/purchases/{purchaseId}/returns", purchase_return_controller::list);
    route.get("/purchases/{purchaseId}/returns/{id}", purchase_return_controller::get);
    route.delete("/purchases/{purchaseId}/returns/{id}", purchase_return_controller::delete);

    route.get(
        "/reports/purchases/inventory/pdf",
        purchase_inventory_report_controller::pdf,
    );
    route.get(
        "/reports/purchases/inventory/excel",
        purchase_inventory_report_controller::excel,
    );
    route.get(
        "/reports/purchases/pdf",
        purchases_report_controller::report_pdf,
    );
    route.get(
        "/reports/purchases/{id}/pdf",
        purchases_report_controller::purchase_pdf,
    );
}
