use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::{
    AllocationDetail, LineDetailResponse, PurchaseDetailResponse, PurchaseReturnAllocationDetailResponse,
    PurchaseReturnDetailResponse, PurchaseReturnLineDetailResponse, StockItemDetail,
};
use crate::features::procurement::purchases::application::dto::response::purchase_list_response::PurchaseListResponse;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::{
    Stock, Warehouse,
};
use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::entity::purchase_line::PurchaseLine;

pub struct PurchaseMapper;

impl PurchaseMapper {
    pub fn to_detail_response(
        purchase: &Purchase,
        all_warehouses: &HashMap<Uuid, Warehouse>,
        stock_by_product: &HashMap<Uuid, Vec<Stock>>,
        paid_amount: f64,
        returned_by_line: &HashMap<Uuid, f64>,
    ) -> PurchaseDetailResponse {
        let lines = purchase
            .lines()
            .iter()
            .map(|line| {
                Self::to_line_detail_response(line, all_warehouses, stock_by_product, returned_by_line)
            })
            .collect();
        let subtotal = purchase.subtotal();
        let returned = purchase.returned_total();
        let balance = (subtotal - returned - paid_amount).max(0.0);
        let returns = purchase
            .returns()
            .iter()
            .map(|returned| PurchaseReturnDetailResponse {
                id: returned.id().value(),
                return_number: returned.return_number().value().to_owned(),
                return_type: returned.return_type().as_str().to_owned(),
                reason: returned.reason().to_owned(),
                total: returned.total(),
                created_by: returned.created_by(),
                created_by_name: returned.created_by_name().to_owned(),
                created_at: returned.created_at().to_owned(),
                lines: returned
                    .lines()
                    .iter()
                    .map(|line| PurchaseReturnLineDetailResponse {
                        purchase_line_id: line.purchase_line_id(),
                        product_id: line.product_id(),
                        quantity: line.quantity(),
                        unit_cost: line.unit_cost(),
                        subtotal: line.subtotal(),
                        allocations: line
                            .allocations()
                            .iter()
                            .map(|allocation| PurchaseReturnAllocationDetailResponse {
                                warehouse_id: allocation.warehouse_id(),
                                allocated: allocation.allocated(),
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect();
        PurchaseDetailResponse {
            id: purchase.id().value(),
            purchase_number: purchase.purchase_number().value().to_owned(),
            supplier_id: purchase.supplier_id(),
            supplier_name: purchase.supplier_name().to_owned(),
            supplier_rif: purchase.supplier_rif().to_owned(),
            created_by: purchase.created_by(),
            created_by_name: purchase.created_by_name().to_owned(),
            status: purchase.effective_status(),
            payment_type: purchase.payment_type().as_str().to_owned(),
            issue_date: purchase.issue_date().to_owned(),
            due_date: purchase.due_date().to_owned(),
            notes: purchase.notes().map(str::to_owned),
            subtotal,
            returned_total: returned,
            total_paid: paid_amount,
            balance,
            confirmed_at: purchase.confirmed_at().map(str::to_owned),
            cancelled_at: purchase.cancelled_at().map(str::to_owned),
            cancelled_reason: purchase.cancelled_reason().map(str::to_owned),
            created_at: purchase.created_at().to_owned(),
            updated_at: purchase.updated_at().to_owned(),
            lines,
            returns,
        }
    }

    pub fn to_list_response(purchase: &Purchase, line_count: i64) -> PurchaseListResponse {
        PurchaseListResponse {
            id: purchase.id().value(),
            purchase_number: purchase.purchase_number().value().to_owned(),
            supplier_id: purchase.supplier_id(),
            supplier_name: purchase.supplier_name().to_owned(),
            status: purchase.effective_status(),
            payment_type: purchase.payment_type().as_str().to_owned(),
            issue_date: purchase.issue_date().to_owned(),
            due_date: purchase.due_date().to_owned(),
            subtotal: purchase.subtotal(),
            line_count,
            created_at: purchase.created_at().to_owned(),
        }
    }

    fn to_line_detail_response(
        line: &PurchaseLine,
        all_warehouses: &HashMap<Uuid, Warehouse>,
        stock_by_product: &HashMap<Uuid, Vec<Stock>>,
        returned_by_line: &HashMap<Uuid, f64>,
    ) -> LineDetailResponse {
        let allocations = line
            .allocations()
            .iter()
            .map(|allocation| {
                let warehouse = all_warehouses.get(&allocation.warehouse_id());
                AllocationDetail {
                    warehouse_id: allocation.warehouse_id(),
                    warehouse_code: warehouse.map(|w| w.code.clone()).unwrap_or_default(),
                    warehouse_name: warehouse.map(|w| w.name.clone()).unwrap_or_default(),
                    allocated_quantity: allocation.quantity(),
                }
            })
            .collect();
        let stock_items = Self::build_stock_items(line.product_id(), all_warehouses, stock_by_product);
        let returned_quantity = returned_by_line
            .get(&line.id().value())
            .copied()
            .unwrap_or(0.0);
        LineDetailResponse {
            id: line.id().value(),
            product_id: line.product_id(),
            product_name: line.product_name().to_owned(),
            product_code: line.product_code().to_owned(),
            quantity: line.quantity(),
            unit_cost: line.unit_cost(),
            subtotal: line.line_total(),
            sell_by_lot: line.sell_by_lot(),
            lot_type: line.lot_type().map(str::to_owned),
            units_per_lot: line.units_per_lot(),
            base_quantity: line.base_quantity(),
            returned_quantity,
            allocations,
            stock_items,
        }
    }

    fn build_stock_items(
        product_id: Uuid,
        all_warehouses: &HashMap<Uuid, Warehouse>,
        stock_by_product: &HashMap<Uuid, Vec<Stock>>,
    ) -> Vec<StockItemDetail> {
        let mut warehouses: Vec<&Warehouse> = all_warehouses.values().collect();
        warehouses.sort_by(|a, b| a.code.cmp(&b.code));
        let stocks = stock_by_product.get(&product_id);
        warehouses
            .into_iter()
            .map(|warehouse| {
                let stock = stocks.and_then(|list| {
                    list.iter().find(|s| s.warehouse_id == warehouse.id)
                });
                StockItemDetail {
                    warehouse_id: warehouse.id,
                    warehouse_code: warehouse.code.clone(),
                    warehouse_name: warehouse.name.clone(),
                    quantity: stock.map(|s| s.quantity).unwrap_or(0.0),
                    reserved: stock.map(|s| s.reserved).unwrap_or(0.0),
                    available: stock.map(|s| s.available).unwrap_or(0.0),
                }
            })
            .collect()
    }
}
