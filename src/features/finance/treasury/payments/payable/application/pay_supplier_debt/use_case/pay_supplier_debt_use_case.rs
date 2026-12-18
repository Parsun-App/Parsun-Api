use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::payable::application::dto::request::pay_supplier_debt_request::PaySupplierDebtRequest;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_payment_response::SupplierPaymentResponse;
use crate::features::finance::treasury::payments::payable::application::mappers::supplier_payment_mapper::SupplierPaymentMapper;
use crate::features::finance::treasury::payments::payable::application::services::supplier_payment_settlement_service::SupplierPaymentSettlementService;
use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment::SupplierPayment;
use crate::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_number::SupplierPaymentNumber;
use crate::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_status::SupplierPaymentStatus;
use crate::features::finance::treasury::payments::payable::infrastructure::persistence::adapters::supplier_payment_repository_adapter::SupplierPaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::payment_voucher::resolve_payment_voucher;
use crate::features::finance::treasury::shared::utils::{current_date, current_timestamp, current_year, require_positive_amount};

pub struct PaySupplierDebtUseCase;

impl PaySupplierDebtUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        supplier_id: Uuid,
        request: PaySupplierDebtRequest,
        actor_id: Option<Uuid>,
        actor_name: &str,
    ) -> FinanceResult<SupplierPaymentResponse> {
        let amount = require_positive_amount(request.amount, "Amount")?;
        let payment_date = match request.payment_date.clone() {
            Some(value) => value,
            None => current_date().await?,
        };
        let voucher_path = resolve_payment_voucher(
            request.reference_number.as_deref(),
            &request.justificante,
            None,
        )
        .await?;
        let repository = SupplierPaymentRepositoryAdapter::new();
        if !repository.supplier_exists(supplier_id).await? {
            return Err(FinanceError::Validation(format!(
                "Supplier not found: {supplier_id}"
            )));
        }
        if repository.has_pending_payment_for_supplier(supplier_id).await? {
            return Err(FinanceError::Validation("El proveedor ya tiene un pago pendiente de validación".into()));
        }
        let year = current_year().await?;
        let sequence = repository.get_next_sequence_for_year(year).await?;
        let now = current_timestamp().await?;
        let payment = SupplierPayment::create(
            SupplierPaymentNumber::of(year, sequence).value(),
            supplier_id,
            amount,
            request.payment_method_id,
            request.reference_number,
            payment_date,
            request.notes,
            actor_id,
            Some(actor_name.to_owned()),
            SupplierPaymentStatus::Applied,
            voucher_path,
            now,
        )?;
        let saved = repository.save(&payment).await?;
        let settled = SupplierPaymentSettlementService::new().settle(saved, actor_id).await?;
        Ok(SupplierPaymentMapper::to_response(&settled))
    }
}
