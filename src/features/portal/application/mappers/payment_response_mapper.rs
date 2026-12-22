use crate::features::portal::application::domain::entity::{Payment, PaymentSplit};
use crate::features::portal::application::dto::response::PaymentSplitResponse;
use crate::features::portal::application::dto::response::{PaymentListResponse, PaymentResponse};
use crate::features::portal::application::mappers::money;

pub struct PaymentResponseMapper;

impl PaymentResponseMapper {
    fn split_responses(splits: &[PaymentSplit]) -> Vec<PaymentSplitResponse> {
        splits
            .iter()
            .map(|split| PaymentSplitResponse {
                id: split.id,
                payment_method_id: split.payment_method_id,
                payment_method_name: split.payment_method_name.clone(),
                source: split.source.clone(),
                amount: money(&split.amount),
                reference_number: split.reference_number.clone(),
                voucher_url: split.voucher_url(),
            })
            .collect()
    }

    pub fn to_response(payment: &Payment) -> PaymentResponse {
        Self::to_response_with_splits(payment, &[])
    }

    pub fn to_response_with_splits(payment: &Payment, splits: &[PaymentSplit]) -> PaymentResponse {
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
            is_advance: payment.is_advance,
            voucher_url: payment.voucher_url(),
            payment_splits: Self::split_responses(splits),
        }
    }

    pub fn to_list_response(payment: &Payment) -> PaymentListResponse {
        Self::to_list_response_with_splits(payment, &[])
    }

    pub fn to_list_response_with_splits(payment: &Payment, splits: &[PaymentSplit]) -> PaymentListResponse {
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
            is_advance: payment.is_advance,
            voucher_url: payment.voucher_url(),
            payment_splits: Self::split_responses(splits),
        }
    }
}
