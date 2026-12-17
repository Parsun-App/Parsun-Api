use laravel::prelude::*;

use crate::features::partners::customers::balance::infrastructure::web::customer_balance_controller;
use crate::features::partners::customers::credit::infrastructure::web::customer_credit_controller;
use crate::features::partners::customers::profile::infrastructure::web::customer_controller;
use crate::features::partners::customers::warehouse_access::infrastructure::web::customer_warehouse_access_controller;
use crate::features::partners::suppliers::infrastructure::web::supplier_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.post("/customers", customer_controller::create);
    route.get("/customers", customer_controller::list);
    route.get("/customers/picker", customer_controller::picker);
    route.get("/customers/credit/overdue", customer_credit_controller::get_overdue_invoices);
    route.get("/customers/{id}", customer_controller::get);
    route.put("/customers/{id}", customer_controller::update);
    route.put("/customers/{id}/portal-password", customer_controller::change_portal_password);
    route.delete("/customers/{id}", customer_controller::delete);

    route.get("/customers/{customerId}/balance", customer_balance_controller::get_balance);
    route.get("/customers/{customerId}/balance/transactions", customer_balance_controller::get_transactions);
    route.post("/customers/{customerId}/balance/advance", customer_balance_controller::create_advance);
    route.post("/customers/{customerId}/balance/refund", customer_balance_controller::create_refund);

    route.get("/customers/{customerId}/credit", customer_credit_controller::get_credit_status);

    route.get("/customers/{customerId}/warehouses", customer_warehouse_access_controller::list_warehouses);
    route.post("/customers/{customerId}/warehouses/{warehouseId}", customer_warehouse_access_controller::grant_access);
    route.delete("/customers/{customerId}/warehouses/{warehouseId}", customer_warehouse_access_controller::revoke_access);

    route.post("/suppliers", supplier_controller::create);
    route.get("/suppliers", supplier_controller::list);
    route.get("/suppliers/{id}", supplier_controller::get);
    route.put("/suppliers/{id}", supplier_controller::update);
    route.delete("/suppliers/{id}", supplier_controller::delete);
}
