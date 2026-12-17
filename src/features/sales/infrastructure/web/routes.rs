use laravel::prelude::*;

use crate::features::sales::invoices::credit_notes::infrastructure::web::credit_note_controller;
use crate::features::sales::invoices::debit_notes::infrastructure::web::debit_note_controller;
use crate::features::sales::invoices::invoices::infrastructure::web::invoice_controller;
use crate::features::sales::invoices::invoices::reporting::infrastructure::web::invoices_report_controller;
use crate::features::sales::invoices::invoices::reporting::infrastructure::web::sales_report_controller;
use crate::features::sales::invoices::returns::infrastructure::web::return_controller;
use crate::features::sales::orders::infrastructure::web::order_controller;
use crate::features::sales::orders::reporting::infrastructure::web::orders_report_controller;
use crate::features::sales::quotes::infrastructure::web::quote_controller;
use crate::features::sales::quotes::reporting::infrastructure::web::quotes_report_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    order_controller::protected_routes(route);
    orders_report_controller::protected_routes(route);
    quote_controller::protected_routes(route);
    quotes_report_controller::protected_routes(route);
    invoice_controller::protected_routes(route);
    invoices_report_controller::protected_routes(route);
    sales_report_controller::protected_routes(route);
    return_controller::protected_routes(route);
    credit_note_controller::protected_routes(route);
    debit_note_controller::protected_routes(route);
}
