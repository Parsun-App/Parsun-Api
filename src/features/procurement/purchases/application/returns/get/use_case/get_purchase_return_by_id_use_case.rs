use uuid::Uuid;

use crate::features::procurement::purchases::application::returns::dto::response::purchase_return_response::PurchaseReturnResponse;
use crate::features::procurement::purchases::application::returns::ports::out::purchase_return_projection_query_gateway::PurchaseReturnProjectionQueryGateway;
use crate::features::procurement::purchases::application::returns::services::purchase_return_response_assembler::PurchaseReturnResponseAssembler;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::domain::repository::purchase_return_repository::PurchaseReturnRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_id::PurchaseReturnId;

pub struct GetPurchaseReturnByIdUseCase<RR, P> {
    return_repository: RR,
    responses: PurchaseReturnResponseAssembler<P>,
}

impl<RR, P> GetPurchaseReturnByIdUseCase<RR, P>
where
    RR: PurchaseReturnRepository,
    P: PurchaseReturnProjectionQueryGateway,
{
    pub fn new(return_repository: RR, responses: PurchaseReturnResponseAssembler<P>) -> Self {
        Self {
            return_repository,
            responses,
        }
    }

    pub async fn execute_global(&self, id: Uuid) -> Result<PurchaseReturnResponse, PurchaseReturnError> {
        let purchase_return = self
            .return_repository
            .find_by_id(PurchaseReturnId::of(id))
            .await?
            .ok_or(PurchaseReturnError::NotFound(id))?;
        self.execute(purchase_return.purchase_id(), id).await
    }

    pub async fn execute(&self, purchase_id: Uuid, id: Uuid) -> Result<PurchaseReturnResponse, PurchaseReturnError> {
        let purchase_return = self
            .return_repository
            .find_by_id(PurchaseReturnId::of(id))
            .await?
            .ok_or(PurchaseReturnError::NotFound(id))?;
        if purchase_return.purchase_id() != purchase_id {
            return Err(PurchaseReturnError::NotFound(id));
        }
        self.responses.to_response(&purchase_return).await
    }
}
