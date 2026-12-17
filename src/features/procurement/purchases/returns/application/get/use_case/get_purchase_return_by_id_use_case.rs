use uuid::Uuid;

use crate::features::procurement::purchases::returns::application::dto::response::purchase_return_response::PurchaseReturnResponse;
use crate::features::procurement::purchases::returns::application::ports::out::purchase_return_projection_query_gateway::PurchaseReturnProjectionQueryGateway;
use crate::features::procurement::purchases::returns::application::services::purchase_return_response_assembler::PurchaseReturnResponseAssembler;
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::returns::domain::repository::purchase_return_repository::PurchaseReturnRepository;
use crate::features::procurement::purchases::returns::domain::valueobjects::purchase_return_id::PurchaseReturnId;

pub struct GetPurchaseReturnByIdUseCase<RR, P> {
    return_repository: RR,
    responses: PurchaseReturnResponseAssembler<P>,
}

impl<RR, P> GetPurchaseReturnByIdUseCase<RR, P>
where
    RR: PurchaseReturnRepository,
    P: PurchaseReturnProjectionQueryGateway,
{
    pub fn new(
        return_repository: RR,
        responses: PurchaseReturnResponseAssembler<P>,
    ) -> Self {
        Self {
            return_repository,
            responses,
        }
    }

    pub async fn execute(&self, id: Uuid) -> Result<PurchaseReturnResponse, PurchaseReturnError> {
        let purchase_return = self
            .return_repository
            .find_by_id(PurchaseReturnId::of(id))
            .await?
            .ok_or(PurchaseReturnError::NotFound(id))?;
        self.responses.to_response(&purchase_return).await
    }
}
