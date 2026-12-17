use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::fulfillment::model::purchase_fulfillment_stage::PurchaseFulfillmentStage;
use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::PurchaseWarehouseGateway;
use crate::features::procurement::purchases::application::services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;

pub struct AdvancePurchaseFulfillmentUseCase<R, W, PAY> {
    purchase_repository: R,
    response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
}

impl<R, W, PAY> AdvancePurchaseFulfillmentUseCase<R, W, PAY>
where
    R: PurchaseRepository,
    W: PurchaseWarehouseGateway,
    PAY: PurchasePaymentQuery,
{
    pub fn new(
        purchase_repository: R,
        response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
    ) -> Self {
        Self {
            purchase_repository,
            response_assembler,
        }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        stage: PurchaseFulfillmentStage,
        _authenticated_user_id: Option<Uuid>,
    ) -> Result<PurchaseDetailResponse, PurchaseError> {
        let mut purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(id))
            .await?
            .ok_or(PurchaseError::NotFound(id))?;
        match stage {
            PurchaseFulfillmentStage::Manufacturing => purchase.mark_manufacturing()?,
            PurchaseFulfillmentStage::Sent => purchase.mark_sent()?,
            PurchaseFulfillmentStage::Receiving => purchase.start_receiving()?,
        }
        let saved = self.purchase_repository.save(&purchase).await?;
        self.response_assembler.to_detail_response(&saved).await
    }
}
