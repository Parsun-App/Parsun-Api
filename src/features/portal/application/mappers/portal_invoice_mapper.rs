use uuid::Uuid;

use crate::features::portal::application::domain::entity::Invoice;
use crate::features::portal::application::dto::response::{
    PortalInvoiceDetailResponse, PortalInvoiceItemResponse, PortalInvoiceListResponse,
};
use crate::features::portal::application::mappers::money;

pub struct PortalInvoiceMapper;

impl PortalInvoiceMapper {
    pub fn to_list_response(invoice: &Invoice) -> PortalInvoiceListResponse {
        PortalInvoiceListResponse {
            id: invoice.id,
            number: invoice.invoice_number.clone(),
            invoice_number: invoice.invoice_number.clone(),
            date: invoice.created_at.clone().into(),
            due_date: None,
            status: invoice.status.clone(),
            total: money(&invoice.total()),
            subtotal: money(&invoice.subtotal),
            balance: money(&invoice.balance()),
            paid_amount: money(&invoice.paid_amount),
            payment_type: invoice.payment_type.clone().unwrap_or_default(),
            created_at: Some(invoice.created_at.clone()),
            pending_approval_amount: money(&invoice.pending_approval_amount),
        }
    }

    pub fn to_detail_response(invoice: &Invoice) -> PortalInvoiceDetailResponse {
        let items: Vec<PortalInvoiceItemResponse> = invoice
            .lines
            .iter()
            .map(|line| PortalInvoiceItemResponse {
                product_id: line.product_id,
                product_code: line.product_code.clone(),
                product_name: line.product_name.clone(),
                quantity: money(&line.quantity),
                unit_price: money(&line.unit_price),
                total: money(&line.line_total),
            })
            .collect();
        PortalInvoiceDetailResponse {
            id: invoice.id,
            number: invoice.invoice_number.clone(),
            invoice_number: invoice.invoice_number.clone(),
            date: invoice.created_at.clone().into(),
            due_date: None,
            status: invoice.status.clone(),
            total: money(&invoice.total()),
            subtotal: money(&invoice.subtotal),
            balance: money(&invoice.balance()),
            paid_amount: money(&invoice.paid_amount),
            payment_type: invoice.payment_type.clone().unwrap_or_default(),
            notes: invoice.notes.clone(),
            created_at: Some(invoice.created_at.clone()),
            lines: items.clone(),
            items,
        }
    }

    pub fn pending_amount(invoices: &[Invoice], customer_id: Uuid, _unused: Uuid) -> f64 {
        let _ = customer_id;
        invoices.iter().map(|invoice| money(&invoice.balance())).sum()
    }
}
