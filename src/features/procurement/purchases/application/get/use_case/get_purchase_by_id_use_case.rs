use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::mappers::purchase_mapper::PurchaseMapper;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::{
    PurchaseWarehouseGateway, Stock, Warehouse,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use crate::features::procurement::purchases::returns::domain::repository::purchase_return_repository::PurchaseReturnRepository;

pub struct GetPurchaseByIdUseCase<R, W, RR> {
    purchase_repository: R,
    warehouse_repository: W,
    purchase_return_repository: RR,
}

impl<R, W, RR> GetPurchaseByIdUseCase<R, W, RR>
where
    R: PurchaseRepository,
    W: PurchaseWarehouseGateway,
    RR: PurchaseReturnRepository,
{
    pub fn new(
        purchase_repository: R,
        warehouse_repository: W,
        purchase_return_repository: RR,
    ) -> Self {
        Self {
            purchase_repository,
            warehouse_repository,
            purchase_return_repository,
        }
    }

    pub async fn execute(&self, id: Uuid) -> Result<PurchaseDetailResponse, PurchaseError> {
        let purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(id))
            .await?
            .ok_or(PurchaseError::NotFound(id))?;

        let all_warehouses: HashMap<Uuid, Warehouse> = self
            .warehouse_repository
            .active_warehouses()
            .await?
            .into_iter()
            .map(|warehouse| (warehouse.id, warehouse))
            .collect();

        let mut stock_by_product: HashMap<Uuid, Vec<Stock>> = HashMap::new();
        for line in purchase.lines() {
            if !stock_by_product.contains_key(&line.product_id()) {
                let stocks = self
                    .warehouse_repository
                    .find_by_product_id(line.product_id())
                    .await?;
                stock_by_product.insert(line.product_id(), stocks);
            }
        }

        let mut returned_by_line: HashMap<Uuid, f64> = HashMap::new();
        for purchase_return in self.purchase_return_repository.find_by_purchase_id(id).await? {
            for line in purchase_return.lines() {
                if let Some(entry) = returned_by_line.get_mut(&line.purchase_line_id()) {
                    *entry += line.quantity();
                } else {
                    returned_by_line.insert(line.purchase_line_id(), line.quantity());
                }
            }
        }

        Ok(PurchaseMapper::to_detail_response(
            &purchase,
            &all_warehouses,
            &stock_by_product,
            0.0,
            &returned_by_line,
        ))
    }
}
