use laravel::prelude::*;

use crate::features::portal::reporting::infrastructure::web::{
    portal_catalog_report_controller, portal_document_report_controller,
};

use super::{
    portal_auth_controller as auth, portal_dashboard_controller as dashboard, portal_invoice_controller as invoices,
    portal_notification_controller as notifications, portal_order_controller as orders,
    portal_payment_controller as payments, portal_product_controller as products, portal_profile_controller as profile,
    portal_quote_controller as quotes,
};

pub fn public_routes(route: &mut Router) {
    route.post("/portal/auth/login", auth::login);
    route.post("/portal/auth/refresh", auth::refresh);
    route.post("/portal/auth/logout", auth::logout);
}

pub fn protected_routes(route: &mut Router) {
    route.patch("/portal/auth/change-password", auth::change_password);
    route.get("/portal/dashboard", dashboard::get_dashboard);

    route.get("/portal/invoices", invoices::list_invoices);
    route.get("/portal/invoices/summary", invoices::get_summary);
    route.get("/portal/invoices/{id}", invoices::get_invoice);

    route.get("/portal/orders", orders::list_orders);
    route.get("/portal/orders/summary", orders::get_summary);
    route.get("/portal/orders/credit", orders::get_credit);
    route.get("/portal/orders/{id}", orders::get_order);
    route.post("/portal/orders", orders::create_order);
    route.put("/portal/orders/{id}", orders::update_order);
    route.patch("/portal/orders/{id}/confirm", orders::confirm_order);
    route.patch("/portal/orders/{id}/cancel", orders::cancel_order);
    route.post("/portal/orders/{id}/payment", orders::pay_order);

    route.get("/portal/quotes", quotes::list_quotes);
    route.get("/portal/quotes/summary", quotes::get_summary);
    route.get("/portal/quotes/{id}", quotes::get_quote);
    route.post("/portal/quotes", quotes::create_quote);
    route.put("/portal/quotes/{id}", quotes::update_quote);
    route.patch("/portal/quotes/{id}/cancel", quotes::cancel_quote);
    route.post("/portal/quotes/{id}/convert", quotes::convert_to_order);

    route.get("/portal/payments", payments::list_payments);
    route.get("/portal/payments/summary", payments::get_summary);
    route.get("/portal/payments/pending-check", payments::pending_check);
    route.post("/portal/payments/register", payments::register_payment);
    route.post("/portal/payments/advance", payments::register_advance_payment);
    route.get("/portal/payments/{id}", payments::get_payment);
    route.post("/portal/invoices/{id}/pay", payments::pay_invoice);
    route.post("/portal/debt/pay", payments::pay_all_debt);
    route.post("/portal/debt/pay-partial", payments::pay_partial_debt);
    route.get("/portal/payment-methods", payments::list_payment_methods);

    route.get("/portal/products", products::list_products);
    portal_catalog_report_controller::protected_routes(route);
    portal_document_report_controller::protected_routes(route);
    route.get("/portal/profile", profile::get_profile);

    route.get("/portal/notifications", notifications::list);
    route.get("/portal/notifications/unread-count", notifications::unread_count);
    route.put("/portal/notifications/read-all", notifications::mark_all_as_read);
    route.put("/portal/notifications/{id}/read", notifications::mark_as_read);
}
