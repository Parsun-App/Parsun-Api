use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_result_response::PaymentResultResponse;
use crate::features::finance::treasury::payments::collection::application::services::payment_split_service::{persist_payment_splits, resolve_finance_payment_splits};
use crate::features::finance::treasury::payments::collection::application::pay_invoice::request::pay_invoice_request::PayInvoiceRequest;
use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::payments::collection::domain::entity::payment_allocation::PaymentAllocation;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_number::PaymentNumber;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_allocation_repository_adapter::PaymentAllocationRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::payment_voucher::resolve_payment_voucher;
use crate::features::finance::treasury::shared::utils::{current_timestamp, current_year};

pub struct PayInvoiceUseCase;

impl PayInvoiceUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        invoice_id: Uuid,
        request: PayInvoiceRequest,
        user_id: Uuid,
        user_name: &str,
    ) -> FinanceResult<PaymentResultResponse> {
        let repository = PaymentRepositoryAdapter::new();
        let allocations = PaymentAllocationRepositoryAdapter::new();
        let invoice = repository
            .invoice_snapshot(invoice_id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Invoice not found: {invoice_id}")))?;
        let available = repository
            .invoice_available_amount(invoice_id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Invoice not found: {invoice_id}")))?;
        let amount = request.amount.clone().unwrap_or(available);
        let has_splits = request.payment_splits.as_ref().is_some_and(|items| !items.is_empty());
        let split_resolution = if has_splits {
            Some(
                resolve_finance_payment_splits(
                    invoice.customer_id,
                    amount.clone(),
                    request.payment_splits.clone(),
                    None,
                    None,
                    None,
                    &request.justificante,
                    &request.justificantes,
                )
                .await?,
            )
        } else {
            None
        };
        let balance_used = if let Some(resolution) = &split_resolution {
            resolution.balance_amount.clone()
        } else if request.use_balance == Some(true) {
            request.balance_amount.clone().unwrap_or_else(|| Decimal::from(0))
        } else {
            Decimal::from(0)
        };
        let payment_amount = amount.clone() - balance_used.clone();
        if balance_used < Decimal::from(0) || balance_used > amount {
            return Err(FinanceError::Validation(
                "Balance amount cannot exceed payment amount".into(),
            ));
        }
        if payment_amount > Decimal::from(0)
            && !has_splits
            && request.payment_method_id.is_none()
        {
            return Err(FinanceError::Validation(
                "Payment method is required when payment amount is greater than zero".into(),
            ));
        }
        let payment_date = request
            .payment_date
            .clone()
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        let voucher_path = if let Some(resolution) = &split_resolution {
            resolution.voucher_path.clone()
        } else {
            resolve_payment_voucher(request.reference_number.as_deref(), &request.justificante, None).await?
        };
        let custom_notes = request
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if balance_used > Decimal::from(0) {
            repository
                .consume_customer_balance(
                    invoice.customer_id,
                    balance_used.clone(),
                    Some(invoice_id),
                    Some(invoice.number.clone()),
                    Some(user_id),
                )
                .await?;
        }
        let year = current_year().await?;
        let sequence = repository.get_next_sequence_for_year(year).await?;
        let now = current_timestamp().await?;
        let source = if payment_amount > Decimal::from(0) {
            PaymentSource::PaymentMethod
        } else {
            PaymentSource::CustomerBalance
        };
        let method_id = if let Some(resolution) = &split_resolution {
            resolution.payment_method_id
        } else if payment_amount > Decimal::from(0) {
            request.payment_method_id
        } else {
            None
        };
        let reference_number = if let Some(resolution) = &split_resolution {
            resolution.reference_number.clone()
        } else {
            request.reference_number
        };
        let mut payment = Payment::create(
            PaymentNumber::of(year, sequence).value(),
            invoice.customer_id,
            amount.clone(),
            balance_used,
            method_id,
            source,
            reference_number,
            payment_date,
            Some(custom_notes.unwrap_or_else(|| format!("Pago de factura {}", invoice.number))),
            Some(user_id),
            Some(user_name.to_owned()),
            PaymentStatus::Applied,
            Some(invoice_id),
            voucher_path,
            now.clone(),
        )?;
        payment.apply(amount.clone(), now.clone())?;
        let saved = repository.save(&payment).await?;
        if let Some(resolution) = &split_resolution {
            persist_payment_splits(saved.id, resolution).await?;
        }
        let allocation = PaymentAllocation::create(saved.id, invoice_id, amount, now)?;
        allocations.save(&allocation).await?;
        repository.recalculate_status(invoice_id).await?;
        Ok(PaymentResultResponse {
            id: None,
            status: "APPLIED".to_owned(),
            message: "Pago registrado exitosamente".to_owned(),
            requires_validation: true,
        })
    }
}
