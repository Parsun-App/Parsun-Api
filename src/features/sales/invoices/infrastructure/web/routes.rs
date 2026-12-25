use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::{credit_note_controller, debit_note_controller, invoice_controller, return_controller};
use crate::features::sales::invoices::reporting::infrastructure::web::{
    invoices_report_controller, returns_report_controller, sales_report_controller,
};

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        invoice_controller::protected_routes(route);
        invoices_report_controller::protected_routes(route);
        sales_report_controller::protected_routes(route);
        returns_report_controller::protected_routes(route);
        return_controller::protected_routes(route);
        credit_note_controller::protected_routes(route);
        debit_note_controller::protected_routes(route);

        route.post("/credit-notes", credit_note_controller::create_standalone);
        route.get("/credit-notes", credit_note_controller::list_global);
        route.get("/credit-notes/{id}", credit_note_controller::get_global);
        route.delete("/credit-notes/{id}", credit_note_controller::delete_global);

        route.post("/debit-notes", debit_note_controller::create_standalone);
        route.get("/debit-notes", debit_note_controller::list_global);
        route.get("/debit-notes/{id}", debit_note_controller::get_global);
        route.delete("/debit-notes/{id}", debit_note_controller::delete_global);

        route.post("/returns", return_controller::create_standalone);
        route.get("/returns", return_controller::list_global);
        route.get("/returns/{id}", return_controller::get_global);
        route.put("/returns/{id}/cancel", return_controller::cancel_global);
    });
}
