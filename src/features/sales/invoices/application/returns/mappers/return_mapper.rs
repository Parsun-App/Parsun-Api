use crate::features::sales::invoices::application::returns::dto::response::{
    return_list_response::ReturnListResponse,
    return_response::{AllocationResponse, ReturnLineResponse, ReturnResponse},
};
use crate::features::sales::invoices::domain::entity::r#return::{Return, ReturnListProjection};

pub struct ReturnMapper;

impl ReturnMapper {
    pub fn to_response(
        returned: &Return,
        invoice_number: &str,
        customer_name: &str,
        customer_rif: &str,
    ) -> ReturnResponse {
        let lines = returned
            .lines()
            .iter()
            .map(|line| ReturnLineResponse {
                product_id: line.product_id(),
                quantity: line.quantity(),
                unit_price: line.unit_price(),
                subtotal: line.subtotal(),
                allocations: line
                    .allocations()
                    .iter()
                    .map(|allocation| AllocationResponse {
                        warehouse_id: allocation.warehouse_id(),
                        warehouse_name: allocation.warehouse_name().to_owned(),
                        allocated: allocation.allocated(),
                    })
                    .collect(),
            })
            .collect();
        ReturnResponse {
            id: returned.id(),
            return_number: returned.return_number().to_owned(),
            invoice_id: returned.invoice_id(),
            invoice_number: invoice_number.to_owned(),
            customer_id: returned.customer_id(),
            customer_name: customer_name.to_owned(),
            customer_rif: customer_rif.to_owned(),
            return_type: returned.return_type().to_owned(),
            reason: returned.reason().to_owned(),
            total: returned.total(),
            created_by: returned.created_by(),
            created_by_name: returned.created_by_name().to_owned(),
            created_at: returned.created_at().to_owned(),
            updated_at: returned.updated_at().to_owned(),
            status: returned.status().to_owned(),
            cancelled_reason: returned.cancelled_reason().map(str::to_owned),
            cancelled_at: returned.cancelled_at().map(str::to_owned),
            cancelled_by: returned.cancelled_by(),
            lines,
        }
    }

    pub fn to_list_response(projection: &ReturnListProjection) -> ReturnListResponse {
        ReturnListResponse {
            id: projection.id,
            return_number: projection.return_number.clone(),
            invoice_id: projection.invoice_id,
            invoice_number: projection.invoice_number.clone(),
            customer_id: projection.customer_id,
            customer_name: projection.customer_name.clone(),
            return_type: projection.return_type.clone(),
            reason: projection.reason.clone(),
            total: projection.total,
            line_count: projection.line_count,
            status: projection.status.clone(),
            created_at: projection.created_at.clone(),
        }
    }
}
