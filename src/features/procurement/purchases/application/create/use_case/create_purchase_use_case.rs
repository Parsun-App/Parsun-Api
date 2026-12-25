use uuid::Uuid;

use crate::features::procurement::purchases::application::create::request::create_purchase_request::CreatePurchaseRequest;
use crate::features::procurement::purchases::application::dto::response::purchase_detail_response::PurchaseDetailResponse;
use crate::features::procurement::purchases::application::ports::out::purchase_actor_gateway::PurchaseActorGateway;
use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::application::ports::out::purchase_product_gateway::PurchaseProductGateway;
use crate::features::procurement::purchases::application::ports::out::purchase_supplier_gateway::PurchaseSupplierGateway;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::PurchaseWarehouseGateway;
use crate::features::procurement::purchases::application::services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler;
use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::entity::purchase::add_days_to_date;
use crate::features::procurement::purchases::domain::entity::purchase::today_string;
use crate::features::procurement::purchases::domain::entity::purchase_line::PurchaseLine;
use crate::features::procurement::purchases::domain::entity::purchase_line_allocation::PurchaseLineAllocation;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::payment_type::PaymentType;
use crate::features::procurement::purchases::domain::valueobjects::purchase_number::PurchaseNumber;

pub struct CreatePurchaseUseCase<R, SG, PG, AG, W, PAY> {
    purchase_repository: R,
    supplier_gateway: SG,
    product_gateway: PG,
    actor_gateway: AG,
    response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
}

impl<R, SG, PG, AG, W, PAY> CreatePurchaseUseCase<R, SG, PG, AG, W, PAY>
where
    R: PurchaseRepository,
    SG: PurchaseSupplierGateway,
    PG: PurchaseProductGateway,
    AG: PurchaseActorGateway,
    W: PurchaseWarehouseGateway,
    PAY: PurchasePaymentQuery,
{
    pub fn new(
        purchase_repository: R,
        supplier_gateway: SG,
        product_gateway: PG,
        actor_gateway: AG,
        response_assembler: PurchaseDetailResponseAssembler<W, PAY>,
    ) -> Self {
        Self {
            purchase_repository,
            supplier_gateway,
            product_gateway,
            actor_gateway,
            response_assembler,
        }
    }

    pub async fn execute(
        &self,
        request: CreatePurchaseRequest,
        authenticated_user_id: Uuid,
    ) -> Result<PurchaseDetailResponse, PurchaseError> {
        let supplier_id = request
            .supplier_id
            .ok_or_else(|| PurchaseError::Validation("Supplier is required".into()))?;
        let supplier = self
            .supplier_gateway
            .find_by_id(supplier_id)
            .await?
            .ok_or_else(|| PurchaseError::Validation(format!("Supplier not found: {supplier_id}")))?;

        let user = self
            .actor_gateway
            .find_by_id(authenticated_user_id)
            .await?
            .ok_or_else(|| PurchaseError::Validation(format!("User not found: {authenticated_user_id}")))?;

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
            let mut line =
                PurchaseLine::create(product.id, product.name, product.code, quantity, unit_cost, allocations)?;
            let base_quantity = if product.sell_by_lot {
                product
                    .units_per_lot
                    .map(|units| quantity * units as f64)
                    .or(Some(quantity))
            } else {
                Some(quantity)
            };
            line.apply_lot(
                product.sell_by_lot,
                product.lot_type,
                product.units_per_lot,
                base_quantity,
            );
            lines.push(line);
        }

        let issue_date = request.issue_date.unwrap_or_else(today_string);
        let credit_days = if request.due_date.is_none() {
            self.supplier_gateway.credit_days(supplier_id).await?
        } else {
            0
        };
        let due_date = request
            .due_date
            .unwrap_or_else(|| add_days_to_date(&issue_date, credit_days as i64));
        let payment_type = PaymentType::parse(request.payment_type.as_deref().unwrap_or("CREDIT"))?;

        let year = issue_date
            .split('-')
            .next()
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(2026);
        let sequence = self.purchase_repository.get_next_sequence_for_year(year).await?;
        let purchase_number = PurchaseNumber::of(year, sequence)?;

        let purchase = Purchase::create(
            purchase_number,
            supplier.id,
            supplier.name,
            supplier.rif,
            user.id,
            user.name,
            payment_type,
            request.notes,
            lines,
            Some(issue_date),
            Some(due_date),
        )?;

        let saved = self.purchase_repository.save(&purchase).await?;
        self.response_assembler.to_detail_response(&saved).await
    }
}
