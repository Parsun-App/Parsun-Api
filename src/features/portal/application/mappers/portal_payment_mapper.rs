use crate::features::portal::application::domain::entity::Payment;
use crate::features::portal::application::dto::response::{
    PortalPaymentDetailResponse, PortalPaymentInvoiceResponse, PortalPaymentListResponse,
};
use crate::features::portal::application::mappers::money;

pub struct PortalPaymentMapper;

impl PortalPaymentMapper {
    pub fn to_list_response(payment: &Payment) -> PortalPaymentListResponse {
        PortalPaymentListResponse {
            id: payment.id,
            number: payment.payment_number.clone(),
            payment_number: payment.payment_number.clone(),
            date: payment.payment_date.clone(),
            payment_date: payment.payment_date.clone(),
            method: payment.payment_method_name.clone().unwrap_or_default(),
            status: payment.status.clone(),
            amount: money(&payment.amount),
            balance_amount: money(&payment.balance_amount),
            cash_amount: money(&(payment.amount.clone() - payment.balance_amount.clone())),
            applied_amount: money(&payment.applied_amount),
            is_advance: payment.is_advance,
            reference: payment.reference_number.clone(),
            reference_number: payment.reference_number.clone(),
            created_at: Some(payment.created_at.clone()),
            payment_splits: Vec::new(),
        }
    }

    pub fn to_detail_response(payment: &Payment, invoice_number: Option<String>) -> PortalPaymentDetailResponse {
        let invoices = Vec::<PortalPaymentInvoiceResponse>::new();
        let _ = invoice_number;
        PortalPaymentDetailResponse {
            id: payment.id,
            number: payment.payment_number.clone(),
            payment_number: payment.payment_number.clone(),
            date: payment.payment_date.clone(),
            method: payment.payment_method_name.clone().unwrap_or_default(),
            status: payment.status.clone(),
            amount: money(&payment.amount),
            balance_amount: money(&payment.balance_amount),
            cash_amount: money(&(payment.amount.clone() - payment.balance_amount.clone())),
            applied_amount: money(&payment.applied_amount),
            is_advance: payment.is_advance,
            reference: payment.reference_number.clone(),
            reference_number: payment.reference_number.clone(),
            notes: payment.notes.clone(),
            created_at: Some(payment.created_at.clone()),
            invoices,
            payment_splits: Vec::new(),
        }
    }
}
