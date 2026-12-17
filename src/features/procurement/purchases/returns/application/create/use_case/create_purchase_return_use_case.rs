use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase::today_string;
use crate::features::procurement::purchases::domain::entity::purchase_line::PurchaseLine;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use crate::features::procurement::purchases::returns::application::create::request::create_purchase_return_request::CreatePurchaseReturnRequest;
use crate::features::procurement::purchases::returns::application::dto::response::purchase_return_response::PurchaseReturnResponse;
use crate::features::procurement::purchases::returns::application::mappers::purchase_return_mapper::PurchaseReturnMapper;
use crate::features::procurement::purchases::returns::application::ports::out::purchase_return_inventory_gateway::{
    PurchaseReturnInventoryGateway, ReturnStockCommand,
};
use crate::features::procurement::purchases::returns::application::ports::out::purchase_return_projection_query_gateway::PurchaseReturnProjectionQueryGateway;
use crate::features::procurement::purchases::returns::application::services::purchase_return_response_assembler::PurchaseReturnResponseAssembler;
use crate::features::procurement::purchases::returns::domain::entity::purchase_return::PurchaseReturn;
use crate::features::procurement::purchases::returns::domain::entity::purchase_return_line::PurchaseReturnLine;
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::returns::domain::repository::purchase_return_repository::PurchaseReturnRepository;
use crate::features::procurement::purchases::returns::domain::valueobjects::purchase_return_number::PurchaseReturnNumber;
use crate::features::procurement::purchases::returns::domain::valueobjects::purchase_return_type::PurchaseReturnType;

pub struct CreatePurchaseReturnUseCase<RR, PR, P, IG> {
    return_repository: RR,
    purchase_repository: PR,
    responses: PurchaseReturnResponseAssembler<P>,
    inventory_gateway: IG,
}

impl<RR, PR, P, IG> CreatePurchaseReturnUseCase<RR, PR, P, IG>
where
    RR: PurchaseReturnRepository,
    PR: PurchaseRepository,
    P: PurchaseReturnProjectionQueryGateway,
    IG: PurchaseReturnInventoryGateway,
{
    pub fn new(
        return_repository: RR,
        purchase_repository: PR,
        responses: PurchaseReturnResponseAssembler<P>,
        inventory_gateway: IG,
    ) -> Self {
        Self {
            return_repository,
            purchase_repository,
            responses,
            inventory_gateway,
        }
    }

    pub async fn execute(
        &self,
        request: CreatePurchaseReturnRequest,
        authenticated_user_id: Uuid,
        user_name: &str,
    ) -> Result<PurchaseReturnResponse, PurchaseReturnError> {
        let purchase_id = request
            .purchase_id
            .ok_or_else(|| PurchaseReturnError::Validation("Purchase is required".into()))?;
        let return_type = PurchaseReturnType::parse(
            request
                .return_type
                .as_deref()
                .ok_or_else(|| PurchaseReturnError::Validation("Return type is required".into()))?,
        )?;
        let reason = request
            .reason
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| PurchaseReturnError::Validation("Reason is required".into()))?;

        let mut purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(purchase_id))
            .await?
            .ok_or(PurchaseReturnError::PurchaseNotFound(purchase_id))?;

        if !purchase.status().can_return() {
            return Err(PurchaseReturnError::InvalidState(format!(
                "Only sent or received purchases can be returned, current status: {}",
                purchase.status().as_str()
            )));
        }

        let line_requests = request.lines.unwrap_or_default();
        if line_requests.is_empty() {
            return Err(PurchaseReturnError::Validation(
                "At least one return line is required".into(),
            ));
        }
        let mut lines = Vec::with_capacity(line_requests.len());
        for line_request in &line_requests {
            lines.push(PurchaseReturnMapper::to_line(line_request)?);
        }

        let already_returned = self.returned_quantities(purchase_id).await?;
        {
            let purchase_lines: HashMap<Uuid, &PurchaseLine> = purchase
                .lines()
                .iter()
                .map(|line| (line.id().value(), line))
                .collect();
            Self::validate_lines(&lines, &purchase_lines, &already_returned)?;
        }

        let total: f64 = lines.iter().map(PurchaseReturnLine::subtotal).sum();
        let year = today_string()
            .split('-')
            .next()
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(2026);
        let sequence = self.return_repository.get_next_sequence_for_year(year).await?;
        let return_number = PurchaseReturnNumber::of(year, sequence)?;

        let purchase_return = PurchaseReturn::create(
            return_number,
            purchase.id().value(),
            purchase.supplier_id(),
            return_type,
            reason,
            total,
            lines,
            authenticated_user_id,
            user_name.to_owned(),
        )?;
        let saved = self.return_repository.save(&purchase_return).await?;

        if purchase.status().has_received_stock() {
            self.inventory_gateway
                .deduct_stock(&ReturnStockCommand::from(&saved, user_name))
                .await?;
        }

        purchase.register_return(total)?;
        self.purchase_repository.save(&purchase).await?;

        self.responses.to_response(&saved).await
    }

    async fn returned_quantities(
        &self,
        purchase_id: Uuid,
    ) -> Result<HashMap<Uuid, f64>, PurchaseReturnError> {
        let mut quantities = HashMap::new();
        for existing in self.return_repository.find_by_purchase_id(purchase_id).await? {
            for line in existing.lines() {
                *quantities.entry(line.purchase_line_id()).or_insert(0.0) += line.quantity();
            }
        }
        Ok(quantities)
    }

    fn validate_lines(
        lines: &[PurchaseReturnLine],
        purchase_lines: &HashMap<Uuid, &PurchaseLine>,
        already_returned: &HashMap<Uuid, f64>,
    ) -> Result<(), PurchaseReturnError> {
        for line in lines {
            let Some(purchase_line) = purchase_lines.get(&line.purchase_line_id()) else {
                return Err(PurchaseReturnError::Validation(format!(
                    "Purchase line not found: {}",
                    line.purchase_line_id()
                )));
            };
            if purchase_line.product_id() != line.product_id() {
                return Err(PurchaseReturnError::Validation(format!(
                    "Product does not belong to purchase line: {}",
                    line.purchase_line_id()
                )));
            }
            let returned = already_returned
                .get(&line.purchase_line_id())
                .copied()
                .unwrap_or(0.0);
            let available = purchase_line.quantity() - returned;
            if line.quantity() > available + 0.0001 {
                return Err(PurchaseReturnError::Validation(format!(
                    "Return quantity exceeds available quantity for line {}: available={}, requested={}",
                    line.purchase_line_id(),
                    available,
                    line.quantity()
                )));
            }
            if (line.allocated_total() - line.quantity()).abs() > 0.0001 {
                return Err(PurchaseReturnError::Validation(format!(
                    "Allocated quantity must equal returned quantity for line {}",
                    line.purchase_line_id()
                )));
            }
        }
        Ok(())
    }
}

