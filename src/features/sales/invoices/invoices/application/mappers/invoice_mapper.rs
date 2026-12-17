use crate::features::sales::invoices::invoices::application::dto::response::{
    invoice_detail_response::{
        InvoiceDetailResponse, InvoiceLineDetailResponse, NoteInfo, ReturnDetail,
        WarehouseAllocationResponse, WarehouseStockDetail,
    },
    invoice_list_response::InvoiceListResponse,
};
use crate::features::sales::invoices::invoices::domain::{
    entity::invoice::{Invoice, InvoiceListProjection},
    exceptions::status_label,
};

pub struct InvoiceMapper;

impl InvoiceMapper {
    pub fn to_detail_response(
        invoice: &Invoice,
        credit_applied: f64,
        debit_applied: f64,
        notes: Vec<NoteInfo>,
        returns: Vec<ReturnDetail>,
    ) -> InvoiceDetailResponse {
        let lines = invoice
            .lines()
            .iter()
            .map(|line| {
                let allocations = line
                    .allocations()
                    .iter()
                    .map(|allocation| WarehouseAllocationResponse {
                        id: allocation.id(),
                        warehouse_id: allocation.warehouse_id(),
                        warehouse_code: allocation.warehouse_code().map(str::to_owned),
                        warehouse_name: allocation.warehouse_name().map(str::to_owned),
                        available: allocation.available(),
                        allocated: allocation.allocated(),
                    })
                    .collect();
                let stocks = line
                    .warehouse_stocks()
                    .iter()
                    .map(|stock| WarehouseStockDetail {
                        warehouse_id: stock.warehouse_id,
                        warehouse_code: stock.warehouse_code.clone(),
                        warehouse_name: stock.warehouse_name.clone(),
                        quantity: stock.quantity,
                        reserved: stock.reserved,
                        available: stock.available,
                    })
                    .collect();
                InvoiceLineDetailResponse {
                    id: line.id(),
                    product_id: line.product_id(),
                    product_name: line.product_name().to_owned(),
                    product_code: line.product_code().to_owned(),
                    quantity: line.quantity(),
                    unit_price: line.unit_price(),
                    line_total: line.line_total(),
                    sell_by_lot: line.sell_by_lot(),
                    lot_type: line.lot_type().map(str::to_owned),
                    units_per_lot: line.units_per_lot(),
                    base_quantity: line.base_quantity(),
                    warehouse_allocations: allocations,
                    warehouse_stocks: stocks,
                    returned_quantity: line.returned_quantity(),
                }
            })
            .collect();
        let total = invoice.calculate_total(credit_applied, debit_applied);
        InvoiceDetailResponse {
            id: invoice.id(),
            invoice_number: invoice.invoice_number().to_owned(),
            customer_id: invoice.customer_id(),
            customer_name: invoice.customer_name().to_owned(),
            customer_rif: invoice.customer_rif().to_owned(),
            created_by: invoice.created_by(),
            created_by_name: invoice.created_by_name().to_owned(),
            order_id: invoice.order_id(),
            order_number: invoice.order_number().map(str::to_owned),
            status: invoice.status().to_owned(),
            status_label: status_label(invoice.status()).to_owned(),
            payment_type: invoice.payment_type().to_owned(),
            notes: invoice.notes().map(str::to_owned),
            subtotal: invoice.subtotal(),
            credit_applied,
            debit_applied,
            total,
            notes_list: notes,
            cancelled_at: invoice.cancelled_at().map(str::to_owned),
            cancelled_reason: invoice.cancelled_reason().map(str::to_owned),
            created_at: invoice.created_at().to_owned(),
            updated_at: invoice.updated_at().to_owned(),
            issue_date: invoice.issue_date().to_owned(),
            due_date: invoice.due_date().to_owned(),
            lines,
            returned_total: invoice.returned_total(),
            return_status: invoice.return_status().map(str::to_owned),
            returns,
        }
    }

    pub fn to_list_response(projection: &InvoiceListProjection) -> InvoiceListResponse {
        let total = if projection.return_status.as_deref() == Some("FULL") {
            0.0
        } else {
            projection.subtotal - projection.returned_total - projection.credit_applied
                + projection.debit_applied
        };
        InvoiceListResponse {
            id: projection.id,
            invoice_number: projection.invoice_number.clone(),
            customer_id: projection.customer_id,
            customer_name: projection.customer_name.clone(),
            status: projection.status.clone(),
            status_label: status_label(&projection.status).to_owned(),
            payment_type: projection.payment_type.clone(),
            subtotal: projection.subtotal,
            total,
            paid_amount: projection.paid_amount,
            credit_applied: projection.credit_applied,
            debit_applied: projection.debit_applied,
            line_count: projection.line_count,
            order_id: projection.order_id,
            order_number: projection.order_number.clone(),
            created_at: projection.created_at.clone(),
            issue_date: projection.issue_date.clone(),
            due_date: projection.due_date.clone(),
            return_status: projection.return_status.clone(),
            overdue: projection.overdue,
        }
    }
}
