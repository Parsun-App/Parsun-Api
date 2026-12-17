use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::returns::application::dto::response::purchase_return_list_response::PurchaseReturnListResponse;
use crate::features::procurement::purchases::returns::application::dto::response::purchase_return_response::PurchaseReturnResponse;
use crate::features::procurement::purchases::returns::application::mappers::purchase_return_mapper::PurchaseReturnMapper;
use crate::features::procurement::purchases::returns::application::ports::out::purchase_return_projection_query_gateway::PurchaseReturnProjectionQueryGateway;
use crate::features::procurement::purchases::returns::domain::entity::purchase_return::PurchaseReturn;
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

pub struct PurchaseReturnResponseAssembler<P> {
    projections: P,
}

impl<P: PurchaseReturnProjectionQueryGateway> PurchaseReturnResponseAssembler<P> {
    pub fn new(projections: P) -> Self {
        Self { projections }
    }

    pub async fn to_response(
        &self,
        purchase_return: &PurchaseReturn,
    ) -> Result<PurchaseReturnResponse, PurchaseReturnError> {
        let purchase = self
            .projections
            .find_purchase(purchase_return.purchase_id())
            .await?;
        let mut warehouse_ids: Vec<Uuid> = purchase_return
            .lines()
            .iter()
            .flat_map(|line| line.allocations().iter().map(|a| a.warehouse_id()))
            .collect();
        warehouse_ids.sort();
        warehouse_ids.dedup();
        let mut warehouse_names: HashMap<Uuid, String> = HashMap::new();
        for id in warehouse_ids {
            let name = self
                .projections
                .find_warehouse_name(id)
                .await?
                .unwrap_or_default();
            warehouse_names.insert(id, name);
        }
        Ok(PurchaseReturnMapper::to_response(
            purchase_return,
            purchase.as_ref(),
            &warehouse_names,
        ))
    }

    pub async fn to_list_response(
        &self,
        purchase_return: &PurchaseReturn,
        line_count: i64,
    ) -> Result<PurchaseReturnListResponse, PurchaseReturnError> {
        let purchase = self
            .projections
            .find_purchase(purchase_return.purchase_id())
            .await?;
        Ok(PurchaseReturnMapper::to_list_response(
            purchase_return,
            purchase.as_ref(),
            line_count,
        ))
    }
}
