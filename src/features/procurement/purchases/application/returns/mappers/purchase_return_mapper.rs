use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::application::returns::create::request::create_purchase_return_request::{
    ReturnLineRequest,
};
use crate::features::procurement::purchases::application::returns::dto::response::purchase_return_list_response::PurchaseReturnListResponse;
use crate::features::procurement::purchases::application::returns::dto::response::purchase_return_response::{
    AllocationResponse, PurchaseReturnResponse, ReturnLineResponse,
};
use crate::features::procurement::purchases::application::returns::ports::out::purchase_return_projection_query_gateway::PurchaseLabels;
use crate::features::procurement::purchases::domain::entity::purchase_return::PurchaseReturn;
use crate::features::procurement::purchases::domain::entity::purchase_return_line::PurchaseReturnLine;
use crate::features::procurement::purchases::domain::entity::purchase_return_line_allocation::PurchaseReturnLineAllocation;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

pub struct PurchaseReturnMapper;

impl PurchaseReturnMapper {
    pub fn to_response(
        purchase_return: &PurchaseReturn,
        purchase: Option<&PurchaseLabels>,
        warehouse_names: &HashMap<Uuid, String>,
    ) -> PurchaseReturnResponse {
        let lines = purchase_return
            .lines()
            .iter()
            .map(|line| Self::to_line_response(line, warehouse_names))
            .collect();
        PurchaseReturnResponse {
            id: purchase_return.id().value(),
            return_number: purchase_return.return_number().value().to_owned(),
            purchase_id: purchase_return.purchase_id(),
            purchase_number: purchase.map(|value| value.number.clone()).unwrap_or_default(),
            supplier_id: purchase_return.supplier_id(),
            supplier_name: purchase.map(|value| value.supplier_name.clone()).unwrap_or_default(),
            supplier_rif: purchase.map(|value| value.supplier_rif.clone()).unwrap_or_default(),
            return_type: purchase_return.return_type().as_str().to_owned(),
            reason: purchase_return.reason().to_owned(),
            total: purchase_return.total(),
            created_by: purchase_return.created_by(),
            created_by_name: purchase_return.created_by_name().to_owned(),
            created_at: purchase_return.created_at().to_owned(),
            updated_at: purchase_return.updated_at().to_owned(),
            status: purchase_return.status().to_owned(),
            cancelled_reason: purchase_return.cancelled_reason().map(str::to_owned),
            cancelled_at: purchase_return.cancelled_at().map(str::to_owned),
            cancelled_by: purchase_return.cancelled_by(),
            lines,
        }
    }

    pub fn to_list_response(
        purchase_return: &PurchaseReturn,
        purchase: Option<&PurchaseLabels>,
        line_count: i64,
    ) -> PurchaseReturnListResponse {
        PurchaseReturnListResponse {
            id: purchase_return.id().value(),
            return_number: purchase_return.return_number().value().to_owned(),
            purchase_id: purchase_return.purchase_id(),
            purchase_number: purchase.map(|value| value.number.clone()).unwrap_or_default(),
            supplier_id: purchase_return.supplier_id(),
            supplier_name: purchase.map(|value| value.supplier_name.clone()).unwrap_or_default(),
            return_type: purchase_return.return_type().as_str().to_owned(),
            reason: purchase_return.reason().to_owned(),
            total: purchase_return.total(),
            line_count,
            status: purchase_return.status().to_owned(),
            created_at: purchase_return.created_at().to_owned(),
        }
    }

    fn to_line_response(line: &PurchaseReturnLine, warehouse_names: &HashMap<Uuid, String>) -> ReturnLineResponse {
        let allocations = line
            .allocations()
            .iter()
            .map(|allocation| AllocationResponse {
                warehouse_id: allocation.warehouse_id(),
                warehouse_name: warehouse_names
                    .get(&allocation.warehouse_id())
                    .cloned()
                    .unwrap_or_default(),
                allocated: allocation.allocated(),
            })
            .collect();
        ReturnLineResponse {
            purchase_line_id: line.purchase_line_id(),
            product_id: line.product_id(),
            quantity: line.quantity(),
            unit_cost: line.unit_cost(),
            subtotal: line.subtotal(),
            allocations,
        }
    }

    pub fn to_line(request: &ReturnLineRequest) -> Result<PurchaseReturnLine, PurchaseReturnError> {
        let purchase_line_id = request
            .purchase_line_id
            .ok_or_else(|| PurchaseReturnError::Validation("Purchase line is required".into()))?;
        let product_id = request
            .product_id
            .ok_or_else(|| PurchaseReturnError::Validation("Product is required".into()))?;
        let quantity = request
            .quantity
            .ok_or_else(|| PurchaseReturnError::Validation("Quantity is required".into()))?;
        let unit_cost = request
            .unit_cost
            .ok_or_else(|| PurchaseReturnError::Validation("Unit cost is required".into()))?;
        let subtotal = request
            .subtotal
            .ok_or_else(|| PurchaseReturnError::Validation("Subtotal is required".into()))?;
        let allocation_requests = request.allocations.clone().unwrap_or_default();
        if allocation_requests.is_empty() {
            return Err(PurchaseReturnError::Validation(
                "At least one allocation is required".into(),
            ));
        }
        let mut allocations = Vec::with_capacity(allocation_requests.len());
        for allocation in allocation_requests {
            let warehouse_id = allocation
                .warehouse_id
                .ok_or_else(|| PurchaseReturnError::Validation("Warehouse is required".into()))?;
            let allocated = allocation
                .allocated
                .ok_or_else(|| PurchaseReturnError::Validation("Allocated quantity is required".into()))?;
            allocations.push(PurchaseReturnLineAllocation::create(warehouse_id, allocated));
        }
        PurchaseReturnLine::create(purchase_line_id, product_id, quantity, unit_cost, subtotal, allocations)
    }
}
