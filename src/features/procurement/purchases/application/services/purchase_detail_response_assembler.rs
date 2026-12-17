use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::mappers::purchase_mapper::PurchaseMapper;
use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::{
    PurchaseWarehouseGateway, Warehouse,
};
use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

pub struct PurchaseDetailResponseAssembler<W, P> {
    warehouses: W,
    payments: P,
}

impl<W: PurchaseWarehouseGateway, P: PurchasePaymentQuery> PurchaseDetailResponseAssembler<W, P> {
    pub fn new(warehouses: W, payments: P) -> Self {
        Self { warehouses, payments }
    }

    pub async fn to_detail_response(
        &self,
        purchase: &Purchase,
    ) -> Result<PurchaseDetailResponse, PurchaseError> {
        self.to_detail_response_with_returns(purchase, HashMap::new()).await
    }

    pub async fn to_detail_response_with_returns(
        &self,
        purchase: &Purchase,
        returned_by_line: HashMap<Uuid, f64>,
    ) -> Result<PurchaseDetailResponse, PurchaseError> {
        let mut warehouse_ids: Vec<Uuid> = purchase
            .lines()
            .iter()
            .flat_map(|line| line.allocations().iter().map(|a| a.warehouse_id()))
            .collect();
        warehouse_ids.sort();
        warehouse_ids.dedup();
        let mut warehouse_details: HashMap<Uuid, Warehouse> = HashMap::new();
        for id in warehouse_ids {
            if let Some(warehouse) = self.warehouses.find_by_id(id).await? {
                warehouse_details.insert(id, warehouse);
            }
        }
        let paid = self.payments.find_paid_amount(purchase.id().value()).await?;
        Ok(PurchaseMapper::to_detail_response(
            purchase,
            &warehouse_details,
            &HashMap::new(),
            paid,
            &returned_by_line,
        ))
    }
}
