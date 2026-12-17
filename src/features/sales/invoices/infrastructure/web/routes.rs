use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::{
    credit_note_controller, debit_note_controller, invoice_controller, return_controller,
};
use crate::features::sales::invoices::reporting::infrastructure::web::{
    invoices_report_controller, sales_report_controller,
};

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            invoice_controller::protected_routes(route);
            invoices_report_controller::protected_routes(route);
            sales_report_controller::protected_routes(route);
            return_controller::protected_routes(route);
            credit_note_controller::protected_routes(route);
            debit_note_controller::protected_routes(route);
    });
}
