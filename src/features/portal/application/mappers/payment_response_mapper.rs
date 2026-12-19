use crate::features::portal::application::domain::entity::Payment;
use crate::features::portal::application::dto::response::{PaymentListResponse, PaymentResponse};
use crate::features::portal::application::mappers::money;

pub struct PaymentResponseMapper;

impl PaymentResponseMapper {
    pub fn to_response(payment: &Payment) -> PaymentResponse {
        PaymentResponse {
            id: payment.id,
            payment_number: payment.payment_number.clone(),
            customer_id: payment.customer_id,
            amount: money(&payment.amount),
            balance_amount: money(&payment.balance_amount),
            cash_amount: money(&(payment.amount.clone() - payment.balance_amount.clone())),
            payment_method_id: payment.payment_method_id,
            reference_number: payment.reference_number.clone(),
            payment_date: payment.payment_date.clone(),
            notes: payment.notes.clone(),
            status: payment.status.clone(),
            applied_amount: money(&payment.applied_amount),
            created_by: payment.created_by,
            created_by_name: payment.created_by_name.clone(),
            created_at: Some(payment.created_at.clone()),
            updated_at: Some(payment.updated_at.clone()),
            cancelled_reason: payment.cancelled_reason.clone(),
            verified_by: payment.verified_by,
            verified_by_name: payment.verified_by_name.clone(),
            verified_at: payment.verified_at.clone(),
            target_invoice_id: payment.target_invoice_id,
            voucher_url: payment.voucher_url(),
        }
    }

    pub fn to_list_response(payment: &Payment) -> PaymentListResponse {
        PaymentListResponse {
            id: payment.id,
            payment_number: payment.payment_number.clone(),
            customer_id: payment.customer_id,
            amount: money(&payment.amount),
            balance_amount: money(&payment.balance_amount),
            cash_amount: money(&(payment.amount.clone() - payment.balance_amount.clone())),
            payment_method_id: payment.payment_method_id,
            reference_number: payment.reference_number.clone(),
            payment_date: payment.payment_date.clone(),
            status: payment.status.clone(),
            applied_amount: money(&payment.applied_amount),
            created_at: Some(payment.created_at.clone()),
            target_invoice_id: payment.target_invoice_id,
            voucher_url: payment.voucher_url(),
        }
    }
}
