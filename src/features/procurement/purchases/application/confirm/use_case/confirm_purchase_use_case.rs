use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::ports::out::inventory_gateway::{
    InventoryGateway, PurchaseStockAllocation, PurchaseStockCommand,
};
use crate::features::procurement::purchases::application::ports::out::purchase_actor_gateway::PurchaseActorGateway;
use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::PurchaseWarehouseGateway;
use crate::features::procurement::purchases::application::ports::out::supplier_credit_gateway::SupplierCreditGateway;
use crate::features::procurement::purchases::application::services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler;
use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::payment_type::PaymentType;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use crate::features::procurement::purchases::returns::domain::repository::purchase_return_repository::PurchaseReturnRepository;

pub struct ConfirmPurchaseUseCase<R, IG, W, PAY, SCG, AG, RR> {
    purchase_repository: R,
    inventory_gateway: IG,
    response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
    supplier_credit_gateway: SCG,
    actor_gateway: AG,
    purchase_return_repository: RR,
}

impl<R, IG, W, PAY, SCG, AG, RR> ConfirmPurchaseUseCase<R, IG, W, PAY, SCG, AG, RR>
where
    R: PurchaseRepository,
    IG: InventoryGateway,
    W: PurchaseWarehouseGateway,
    PAY: PurchasePaymentQuery,
    SCG: SupplierCreditGateway,
    AG: PurchaseActorGateway,
    RR: PurchaseReturnRepository,
{
    pub fn new(
        purchase_repository: R,
        inventory_gateway: IG,
        response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
        supplier_credit_gateway: SCG,
        actor_gateway: AG,
        purchase_return_repository: RR,
    ) -> Self {
        Self {
            purchase_repository,
            inventory_gateway,
            response_assembler,
            supplier_credit_gateway,
            actor_gateway,
            purchase_return_repository,
        }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        confirmation_password: Option<String>,
        authenticated_user_id: Option<Uuid>,
    ) -> Result<PurchaseDetailResponse, PurchaseError> {
        let mut purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(id))
            .await?
            .ok_or(PurchaseError::NotFound(id))?;

        self.authorize_credit(&purchase, confirmation_password.as_deref(), authenticated_user_id)
            .await?;
        purchase.confirm()?;
        self.add_stock_from_purchase(&purchase).await?;
        let saved = self.purchase_repository.save(&purchase).await?;
        self.response_assembler.to_detail_response(&saved).await
    }

    async fn authorize_credit(
        &self,
        purchase: &Purchase,
        confirmation_password: Option<&str>,
        authenticated_user_id: Option<Uuid>,
    ) -> Result<(), PurchaseError> {
        if purchase.payment_type() != PaymentType::Credit {
            return Ok(());
        }
        let available = self
            .supplier_credit_gateway
            .is_credit_available(purchase.supplier_id(), purchase.subtotal())
            .await?;
        if available {
            return Ok(());
        }
        let password = confirmation_password
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                PurchaseError::Validation(
                    "Se requiere contrasena para confirmar compras que exceden el limite de credito"
                        .into(),
                )
            })?;
        let Some(user_id) = authenticated_user_id else {
            return Err(PurchaseError::Validation("Contrasena incorrecta".into()));
        };
        let matches = self.actor_gateway.matches_password(user_id, password).await?;
        if !matches {
            return Err(PurchaseError::Validation("Contrasena incorrecta".into()));
        }
        Ok(())
    }

    async fn add_stock_from_purchase(&self, purchase: &Purchase) -> Result<(), PurchaseError> {
        let returned = self.returned_quantities(purchase.id().value()).await?;
        let mut allocations = Vec::new();
        for line in purchase.lines() {
            for allocation in line.allocations() {
                let key = format!("{}:{}", line.id().value(), allocation.warehouse_id());
                let returned_quantity = returned.get(&key).copied().unwrap_or(0.0);
                let net = allocation.quantity() - returned_quantity;
                if net > 0.0 {
                    allocations.push(PurchaseStockAllocation {
                        warehouse_id: allocation.warehouse_id(),
                        product_id: line.product_id(),
                        quantity: net,
                    });
                }
            }
        }
        if allocations.is_empty() {
            return Ok(());
        }
        let command = PurchaseStockCommand {
            purchase_id: purchase.id().value(),
            purchase_number: purchase.purchase_number().value().to_owned(),
            allocations,
        };
        self.inventory_gateway.receive(&command).await
    }

    async fn returned_quantities(
        &self,
        purchase_id: Uuid,
    ) -> Result<HashMap<String, f64>, PurchaseError> {
        let mut quantities = HashMap::new();
        for purchase_return in self
            .purchase_return_repository
            .find_by_purchase_id(purchase_id)
            .await?
        {
            for line in purchase_return.lines() {
                for allocation in line.allocations() {
                    let key = format!("{}:{}", line.purchase_line_id(), allocation.warehouse_id());
                    *quantities.entry(key).or_insert(0.0) += allocation.allocated();
                }
            }
        }
        Ok(quantities)
    }
}
