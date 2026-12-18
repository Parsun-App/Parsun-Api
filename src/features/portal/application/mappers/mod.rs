pub mod customer_response_mapper;
pub mod invoice_response_mapper;
pub mod order_response_mapper;
pub mod payment_response_mapper;
pub mod portal_invoice_mapper;
pub mod portal_order_mapper;
pub mod portal_payment_mapper;
pub mod portal_quote_mapper;
pub mod quote_response_mapper;

use laravel::numeric::Decimal;

pub fn money(value: &Decimal) -> f64 {
    value.to_f64().unwrap_or(0.0)
}

pub fn money_opt(value: &Option<Decimal>) -> Option<f64> {
    value.as_ref().map(money)
}
