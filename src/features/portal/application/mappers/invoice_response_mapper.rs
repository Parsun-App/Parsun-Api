use crate::features::portal::application::dto::response::{
    InvoiceDetailResponse, InvoiceLineDetailResponse, InvoiceWarehouseStockDetail,
    WarehouseAllocationResponse,
};
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::domain::entity::Invoice;

pub struct InvoiceResponseMapper;

impl InvoiceResponseMapper {
    pub fn to_detail_response(invoice: &Invoice) -> InvoiceDetailResponse {
        let lines = invoice
            .lines
            .iter()
            .map(|line| InvoiceLineDetailResponse {
                id: line.id,
                product_id: line.product_id,
                product_name: line.product_name.clone(),
                product_code: line.product_code.clone(),
                quantity: money(&line.quantity),
                unit_price: money(&line.unit_price),
                line_total: money(&line.line_total),
                sell_by_lot: line.sell_by_lot,
                lot_type: line.lot_type.clone(),
                units_per_lot: line.units_per_lot,
                base_quantity: money(&line.base_quantity),
                warehouse_allocations: line
                    .allocations
                    .iter()
                    .map(|allocation| WarehouseAllocationResponse {
                        id: allocation.id,
                        warehouse_id: allocation.warehouse_id,
                        warehouse_code: allocation.warehouse_code.clone(),
                        warehouse_name: allocation.warehouse_name.clone(),
                        available: money(&allocation.available),
                        allocated: money(&allocation.allocated),
                    })
                    .collect(),
                warehouse_stocks: Vec::<InvoiceWarehouseStockDetail>::new(),
                returned_quantity: money(&line.returned_quantity),
            })
            .collect();
        InvoiceDetailResponse {
            id: invoice.id,
            invoice_number: invoice.invoice_number.clone(),
            customer_id: invoice.customer_id,
            customer_name: invoice.customer_name.clone(),
            customer_rif: invoice.customer_rif.clone(),
            created_by: invoice.created_by,
            created_by_name: invoice.created_by_name.clone(),
            order_id: invoice.order_id,
            order_number: invoice.order_number.clone(),
            status: invoice.status.clone(),
            status_label: invoice.status_label().to_owned(),
            payment_type: invoice.payment_type.clone().unwrap_or_default(),
            notes: invoice.notes.clone(),
            subtotal: money(&invoice.subtotal),
            credit_applied: money(&invoice.credit_applied),
            debit_applied: money(&invoice.debit_applied),
            total: money(&invoice.total()),
            notes_list: Vec::new(),
            cancelled_at: invoice.cancelled_at.clone(),
            cancelled_reason: invoice.cancelled_reason.clone(),
            created_at: Some(invoice.created_at.clone()),
            updated_at: Some(invoice.updated_at.clone()),
            issue_date: invoice.issue_date.clone(),
            due_date: invoice.due_date.clone(),
            lines,
            returned_total: money(&invoice.returned_total),
            return_status: invoice.return_status.clone(),
            returns: Vec::new(),
        }
    }
}
