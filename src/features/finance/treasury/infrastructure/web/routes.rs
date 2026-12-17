use laravel::prelude::*;

use crate::features::finance::treasury::payables::infrastructure::web::payables_controller;
use crate::features::finance::treasury::payables::reporting::infrastructure::web::payables_reports_controller;
use crate::features::finance::treasury::payment_methods::infrastructure::web::payment_method_controller;
use crate::features::finance::treasury::payments::collection::infrastructure::web::payment_controller;
use crate::features::finance::treasury::payments::payable::infrastructure::web::{supplier_balance_controller, supplier_payment_controller};
use crate::features::finance::treasury::payments::reporting::infrastructure::web::payment_reports_controller;
use crate::features::finance::treasury::receivables::infrastructure::web::receivables_controller;
use crate::features::finance::treasury::receivables::reporting::infrastructure::web::receivables_reports_controller;

pub fn public_routes(route: &mut Router) {
    let _ = route;
}

pub fn protected_routes(route: &mut Router) {
    route.post("/payment-methods", payment_method_controller::create);
    route.get("/payment-methods", payment_method_controller::list);
    route.get("/payment-methods/{id}", payment_method_controller::get_by_id);
    route.put("/payment-methods/{id}", payment_method_controller::update);
    route.patch("/payment-methods/{id}/toggle", payment_method_controller::toggle);
    route.delete("/payment-methods/{id}", payment_method_controller::delete);

    route.post("/payments", payment_controller::create);
    route.get("/payments", payment_controller::get_all);
    route.get("/payments/{id}", payment_controller::get_by_id);
    route.post("/payments/{id}/approve", payment_controller::approve);
    route.post("/payments/{id}/reject", payment_controller::reject);
    route.post("/payments/invoices/{invoiceId}/pay", payment_controller::pay_invoice);
    route.post("/payments/customers/{customerId}/pay-all", payment_controller::pay_all_customer_debt);
    route.post("/payments/customers/{customerId}/pay-partial", payment_controller::pay_partial_debt);
    route.put("/payments/{id}", payment_controller::update);
    route.delete("/payments/{id}", payment_controller::delete);

    route.get("/receivables/summary", receivables_controller::get_summary);
    route.get("/receivables/customers", receivables_controller::get_customers_with_debt);
    route.get("/receivables/customers/{id}", receivables_controller::get_customer_debt);
    route.get("/receivables/customers/{id}/invoices", receivables_controller::get_customer_invoices);
    route.get("/receivables/payments/history", receivables_controller::get_payment_history);
    route.get("/receivables/customers/{id}/payment-history", receivables_controller::get_customer_payment_history);

    route.get("/payables/summary", payables_controller::get_summary);
    route.get("/payables/suppliers", payables_controller::get_suppliers);
    route.get("/payables/suppliers/{id}", payables_controller::get_supplier);
    route.get("/payables/suppliers/{id}/purchases", payables_controller::get_supplier_purchases);
    route.get("/payables/payments/history", payables_controller::get_payment_history);
    route.get("/payables/suppliers/{id}/payment-history", payables_controller::get_supplier_payment_history);

    route.post("/supplier-payments", supplier_payment_controller::create);
    route.post("/supplier-payments/purchases/{purchaseId}/pay", supplier_payment_controller::pay_purchase);
    route.post("/supplier-payments/suppliers/{supplierId}/pay-all", supplier_payment_controller::pay_all);
    route.post("/supplier-payments/suppliers/{supplierId}/pay-partial", supplier_payment_controller::pay_partial);
    route.post("/supplier-payments/{id}/approve", supplier_payment_controller::approve);
    route.post("/supplier-payments/{id}/reject", supplier_payment_controller::reject);
    route.get("/supplier-payments", supplier_payment_controller::get_all);
    route.delete("/supplier-payments/{id}", supplier_payment_controller::delete);

    route.get("/suppliers/{supplierId}/balance", supplier_balance_controller::get);
    route.get("/suppliers/{supplierId}/balance/transactions", supplier_balance_controller::transactions);
    route.post("/suppliers/{supplierId}/balance/advance", supplier_balance_controller::advance);
    route.post("/suppliers/{supplierId}/balance/refund", supplier_balance_controller::refund);

    route.get("/reports/finance/accounts-payable/pdf", payables_reports_controller::accounts_payable_pdf);
    route.get("/reports/finance/accounts-receivable/pdf", receivables_reports_controller::accounts_receivable_pdf);
    route.get("/reports/finance/collections/pdf", receivables_reports_controller::collections_pdf);
    route.get("/reports/finance/payments/{id}/pdf", payment_reports_controller::payment_pdf);
    route.get("/reports/finance/payment-history/pdf", payment_reports_controller::payment_history_pdf);
}
