use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_payment_response::SupplierPaymentResponse;
use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment::SupplierPayment;

pub struct SupplierPaymentMapper;

impl SupplierPaymentMapper {
    pub fn to_response(payment: &SupplierPayment) -> SupplierPaymentResponse {
        SupplierPaymentResponse {
            id: payment.id,
            payment_number: payment.payment_number.clone(),
            supplier_id: payment.supplier_id,
            amount: payment.amount.to_f64().unwrap_or(0.0),
            applied_amount: payment.applied_amount.to_f64().unwrap_or(0.0),
            payment_method_id: payment.payment_method_id,
            source: payment.source.as_str().to_owned(),
            reference_number: payment.reference_number.clone(),
            payment_date: payment.payment_date.clone(),
            notes: payment.notes.clone(),
            status: payment.status.as_str().to_owned(),
            voucher_url: payment
                .voucher_path
                .as_ref()
                .map(|path| format!("/api/files/{path}")),
            created_at: payment.created_at.clone(),
        }
    }
}
