use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::application::ports::out::purchase_product_gateway::PurchaseProductGateway;
use crate::features::procurement::purchases::application::ports::out::purchase_supplier_gateway::PurchaseSupplierGateway;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::PurchaseWarehouseGateway;
use crate::features::procurement::purchases::application::services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler;
use crate::features::procurement::purchases::application::update::request::update_purchase_request::UpdatePurchaseRequest;
use crate::features::procurement::purchases::domain::entity::purchase::add_days_to_date;
use crate::features::procurement::purchases::domain::entity::purchase_line::PurchaseLine;
use crate::features::procurement::purchases::domain::entity::purchase_line_allocation::PurchaseLineAllocation;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::payment_type::PaymentType;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;

pub struct UpdatePurchaseUseCase<R, PG, SG, W, PAY> {
    purchase_repository: R,
    product_gateway: PG,
    supplier_gateway: SG,
    response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
}

impl<R, PG, SG, W, PAY> UpdatePurchaseUseCase<R, PG, SG, W, PAY>
where
    R: PurchaseRepository,
    PG: PurchaseProductGateway,
    SG: PurchaseSupplierGateway,
    W: PurchaseWarehouseGateway,
    PAY: PurchasePaymentQuery,
{
    pub fn new(
        purchase_repository: R,
        product_gateway: PG,
        supplier_gateway: SG,
        response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
    ) -> Self {
        Self {
            purchase_repository,
            product_gateway,
            supplier_gateway,
            response_assembler,
        }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdatePurchaseRequest,
    ) -> Result<PurchaseDetailResponse, PurchaseError> {
        let mut purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(id))
            .await?
            .ok_or(PurchaseError::NotFound(id))?;

        let line_requests = request.lines.unwrap_or_default();
        if line_requests.is_empty() {
            return Err(PurchaseError::Validation(
                "At least one purchase line is required".into(),
            ));
        }
        let mut lines = Vec::with_capacity(line_requests.len());
        for line_request in line_requests {
            let product_id = line_request
                .product_id
                .ok_or_else(|| PurchaseError::Validation("Product is required".into()))?;
            let quantity = line_request
                .quantity
                .ok_or_else(|| PurchaseError::Validation("Quantity is required".into()))?;
            let unit_cost = line_request
                .unit_cost
                .ok_or_else(|| PurchaseError::Validation("Unit cost is required".into()))?;
            let product = self
                .product_gateway
                .find_by_id(product_id)
                .await?
                .ok_or_else(|| PurchaseError::Validation(format!("Product not found: {product_id}")))?;
            let allocations = if let Some(warehouse_id) = request.warehouse_id {
                vec![PurchaseLineAllocation::create(warehouse_id, quantity)?]
            } else {
                let allocation_requests = line_request.warehouse_allocations.unwrap_or_default();
                if allocation_requests.is_empty() {
                    return Err(PurchaseError::Validation(
                        "At least one warehouse allocation is required".into(),
                    ));
                }
                let mut allocations = Vec::with_capacity(allocation_requests.len());
                for allocation in allocation_requests {
                    let warehouse_id = allocation
                        .warehouse_id
                        .ok_or_else(|| PurchaseError::Validation("Warehouse is required".into()))?;
                    let allocated_quantity = allocation
                        .quantity
                        .ok_or_else(|| PurchaseError::Validation("Allocated quantity is required".into()))?;
                    allocations.push(PurchaseLineAllocation::create(warehouse_id, allocated_quantity)?);
                }
                allocations
            };
            lines.push(PurchaseLine::create(
                product.id,
                product.name,
                product.code,
                quantity,
                unit_cost,
                allocations,
            )?);
        }

        if request.payment_type.is_some() || request.issue_date.is_some() || request.due_date.is_some() {
            let payment_type = match request.payment_type.as_deref().filter(|v| !v.trim().is_empty()) {
                Some(value) => PaymentType::parse(value)?,
                None => purchase.payment_type(),
            };
            let issue_date = request
                .issue_date
                .clone()
                .unwrap_or_else(|| purchase.issue_date().to_owned());
            let due_date = match request.due_date.clone() {
                Some(value) => value,
                None => {
                    let days = self.supplier_gateway.credit_days(purchase.supplier_id()).await?;
                    add_days_to_date(&issue_date, days as i64)
                }
            };
            purchase.update_payment_terms(payment_type, Some(issue_date), Some(due_date))?;
        }

        purchase.update(request.notes, lines)?;
        let saved = self.purchase_repository.save(&purchase).await?;
        self.response_assembler.to_detail_response(&saved).await
    }
}
