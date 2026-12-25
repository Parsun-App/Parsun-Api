use uuid::Uuid;

use crate::features::platform::auth::authentication::application::services::auth_service;
use crate::features::procurement::purchases::application::returns::cancel::request::cancel_purchase_return_request::CancelPurchaseReturnRequest;
use crate::features::procurement::purchases::application::returns::ports::out::purchase_return_inventory_gateway::{
    PurchaseReturnInventoryGateway, ReturnStockCommand,
};
use crate::features::procurement::purchases::domain::entity::purchase_return::PurchaseReturn;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::repository::purchase_return_repository::PurchaseReturnRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_id::PurchaseReturnId;

pub struct CancelPurchaseReturnUseCase<RR, PR, IG> {
    return_repository: RR,
    purchase_repository: PR,
    inventory_gateway: IG,
}

impl<RR, PR, IG> CancelPurchaseReturnUseCase<RR, PR, IG>
where
    RR: PurchaseReturnRepository,
    PR: PurchaseRepository,
    IG: PurchaseReturnInventoryGateway,
{
    pub fn new(return_repository: RR, purchase_repository: PR, inventory_gateway: IG) -> Self {
        Self {
            return_repository,
            purchase_repository,
            inventory_gateway,
        }
    }

    pub async fn execute_global(
        &self,
        id: Uuid,
        request: CancelPurchaseReturnRequest,
        authenticated_user_id: Uuid,
        user_name: &str,
    ) -> Result<(), PurchaseReturnError> {
        let purchase_return = self
            .return_repository
            .find_by_id(PurchaseReturnId::of(id))
            .await?
            .ok_or(PurchaseReturnError::NotFound(id))?;
        self.execute(purchase_return.purchase_id(), id, request, authenticated_user_id, user_name)
            .await
    }

    pub async fn execute(
        &self,
        purchase_id: Uuid,
        id: Uuid,
        request: CancelPurchaseReturnRequest,
        authenticated_user_id: Uuid,
        user_name: &str,
    ) -> Result<(), PurchaseReturnError> {
        let reason = request
            .reason
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PurchaseReturnError::Validation("Cancellation reason is required".into()))?;
        if reason.chars().count() > 500 {
            return Err(PurchaseReturnError::Validation(
                "Cancellation reason cannot exceed 500 characters".into(),
            ));
        }
        let password = request.confirmation_password.unwrap_or_default();
        auth_service::verify_password(authenticated_user_id, &password)
            .await
            .map_err(|error| PurchaseReturnError::Validation(error.to_string()))?;
        let return_id = PurchaseReturnId::of(id);
        let purchase_return = self
            .return_repository
            .find_by_id(return_id)
            .await?
            .ok_or(PurchaseReturnError::NotFound(id))?;
        if purchase_return.purchase_id() != purchase_id {
            return Err(PurchaseReturnError::NotFound(id));
        }
        if purchase_return.is_cancelled() {
            return Err(PurchaseReturnError::InvalidState(
                "Purchase return is already cancelled".into(),
            ));
        }
        let mut purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(purchase_id))
            .await?
            .ok_or(PurchaseReturnError::PurchaseNotFound(purchase_id))?;

        if Self::deducted_stock_at_creation(&purchase, &purchase_return) {
            self.inventory_gateway
                .restore_stock(&ReturnStockCommand::from(&purchase_return, user_name))
                .await?;
        }

        purchase.remove_return(purchase_return.total())?;
        self.purchase_repository.save(&purchase).await?;
        self.return_repository.cancel(return_id, &reason, authenticated_user_id).await
    }

    fn deducted_stock_at_creation(
        purchase: &crate::features::procurement::purchases::domain::entity::purchase::Purchase,
        purchase_return: &PurchaseReturn,
    ) -> bool {
        if !purchase.status().has_received_stock() {
            return false;
        }
        match purchase.confirmed_at() {
            None => true,
            Some(confirmed_at) => purchase_return.created_at() > confirmed_at,
        }
    }
}
