use uuid::Uuid;

use crate::features::procurement::purchases::application::cancel::request::cancel_purchase_request::CancelPurchaseRequest;
use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::ports::out::inventory_gateway::{
    InventoryGateway, PurchaseStockAllocation, PurchaseStockCommand,
};
use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::PurchaseWarehouseGateway;
use crate::features::procurement::purchases::application::services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;

pub struct CancelPurchaseUseCase<R, IG, W, PAY> {
    purchase_repository: R,
    inventory_gateway: IG,
    response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
}

impl<R, IG, W, PAY> CancelPurchaseUseCase<R, IG, W, PAY>
where
    R: PurchaseRepository,
    IG: InventoryGateway,
    W: PurchaseWarehouseGateway,
    PAY: PurchasePaymentQuery,
{
    pub fn new(
        purchase_repository: R,
        inventory_gateway: IG,
        response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
    ) -> Self {
        Self {
            purchase_repository,
            inventory_gateway,
            response_assembler,
        }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: CancelPurchaseRequest,
    ) -> Result<PurchaseDetailResponse, PurchaseError> {
        let mut purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(id))
            .await?
            .ok_or(PurchaseError::NotFound(id))?;
        let previous_status = purchase.status();
        let reason = request.reason.unwrap_or_default();
        purchase.cancel(&reason)?;

        if previous_status.has_received_stock() {
            let allocations = purchase
                .lines()
                .iter()
                .flat_map(|line| {
                    line.allocations().iter().map(|allocation| PurchaseStockAllocation {
                        warehouse_id: allocation.warehouse_id(),
                        product_id: line.product_id(),
                        quantity: allocation.quantity(),
                    })
                })
                .collect();
            let command = PurchaseStockCommand {
                purchase_id: purchase.id().value(),
                purchase_number: purchase.purchase_number().value().to_owned(),
                allocations,
            };
            self.inventory_gateway.reverse_receipt(&command).await?;
        }

        let saved = self.purchase_repository.save(&purchase).await?;
        self.response_assembler.to_detail_response(&saved).await
    }
}
