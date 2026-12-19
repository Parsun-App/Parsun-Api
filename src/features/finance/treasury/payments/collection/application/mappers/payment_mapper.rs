use crate::features::finance::treasury::payments::collection::application::dto::response::payment_list_response::PaymentListResponse;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;

pub struct PaymentMapper;

impl PaymentMapper {
    fn amount(value: &laravel::numeric::Decimal) -> f64 {
        value.to_f64().unwrap_or(0.0)
    }

    fn voucher_url(payment: &Payment) -> Option<String> {
        payment.voucher_path.as_ref().map(|path| format!("/api/files/{path}"))
    }

    pub fn to_response(payment: &Payment) -> PaymentResponse {
        PaymentResponse {
            id: payment.id,
            payment_number: payment.payment_number.clone(),
            customer_id: payment.customer_id,
            amount: Self::amount(&payment.amount),
            balance_amount: Self::amount(&payment.balance_amount),
            cash_amount: Self::amount(&(payment.amount.clone() - payment.balance_amount.clone())),
            payment_method_id: payment.payment_method_id,
            reference_number: payment.reference_number.clone(),
            payment_date: payment.payment_date.clone(),
            notes: payment.notes.clone(),
            status: payment.status.as_str().to_owned(),
            applied_amount: Self::amount(&payment.applied_amount),
            created_by: payment.created_by,
            created_by_name: payment.created_by_name.clone(),
            created_at: payment.created_at.clone(),
            updated_at: payment.updated_at.clone(),
            cancelled_reason: payment.cancelled_reason.clone(),
            verified_by: payment.verified_by,
            verified_by_name: payment.verified_by_name.clone(),
            verified_at: payment.verified_at.clone(),
            target_invoice_id: payment.target_invoice_id,
            voucher_url: Self::voucher_url(payment),
        }
    }

    pub fn to_list_response(payment: &Payment) -> PaymentListResponse {
        PaymentListResponse {
            id: payment.id,
            payment_number: payment.payment_number.clone(),
            customer_id: payment.customer_id,
            amount: Self::amount(&payment.amount),
            balance_amount: Self::amount(&payment.balance_amount),
            cash_amount: Self::amount(&(payment.amount.clone() - payment.balance_amount.clone())),
            payment_method_id: payment.payment_method_id,
            reference_number: payment.reference_number.clone(),
            payment_date: payment.payment_date.clone(),
            status: payment.status.as_str().to_owned(),
            applied_amount: Self::amount(&payment.applied_amount),
            created_at: payment.created_at.clone(),
            target_invoice_id: payment.target_invoice_id,
            voucher_url: Self::voucher_url(payment),
        }
    }
}
