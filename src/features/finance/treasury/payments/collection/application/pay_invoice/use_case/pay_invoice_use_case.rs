use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_result_response::PaymentResultResponse;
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
        let balance_used = if request.use_balance == Some(true) {
            request.balance_amount.clone().unwrap_or_else(|| Decimal::from(0))
        } else {
            Decimal::from(0)
        };
        let payment_amount = amount.clone() - balance_used.clone();
        if payment_amount <= Decimal::from(0) && balance_used <= Decimal::from(0) {
            return Err(FinanceError::Validation(
                "Payment amount must be greater than zero".into(),
            ));
        }
        if payment_amount > Decimal::from(0) && request.payment_method_id.is_none() {
            return Err(FinanceError::Validation(
                "Payment method is required when payment amount is greater than zero".into(),
            ));
        }
        let payment_date = request
            .payment_date
            .clone()
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        let voucher_path = resolve_payment_voucher(
            request.reference_number.as_deref(),
            &request.justificante,
            None,
        )
        .await?;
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
        if payment_amount > Decimal::from(0) {
            let sequence = repository.get_next_sequence_for_year(year).await?;
            let now = current_timestamp().await?;
            let payment = Payment::create(
                PaymentNumber::of(year, sequence).value(),
                invoice.customer_id,
                payment_amount.clone(),
                request.payment_method_id,
                PaymentSource::PaymentMethod,
                request.reference_number.clone(),
                payment_date.clone(),
                Some(
                    custom_notes
                        .clone()
                        .unwrap_or_else(|| format!("Pago de factura {}", invoice.number)),
                ),
                Some(user_id),
                Some(user_name.to_owned()),
                PaymentStatus::Applied,
                Some(invoice_id),
                voucher_path.clone(),
                now.clone(),
            )?;
            let saved = repository.save(&payment).await?;
            let allocation = PaymentAllocation::create(saved.id, invoice_id, payment_amount.clone(), now.clone())?;
            allocations.save(&allocation).await?;
            let mut applied = saved;
            applied.apply(payment_amount, now)?;
            repository.save(&applied).await?;
        }
        if balance_used > Decimal::from(0) {
            let sequence = repository.get_next_sequence_for_year(year).await?;
            let now = current_timestamp().await?;
            let payment = Payment::create(
                PaymentNumber::of(year, sequence).value(),
                invoice.customer_id,
                balance_used.clone(),
                None,
                PaymentSource::CustomerBalance,
                None,
                payment_date,
                Some(
                    custom_notes
                        .unwrap_or_else(|| format!("Pago con saldo a favor - Factura {}", invoice.number)),
                ),
                Some(user_id),
                Some(user_name.to_owned()),
                PaymentStatus::Applied,
                Some(invoice_id),
                voucher_path,
                now.clone(),
            )?;
            let saved = repository.save(&payment).await?;
            let allocation = PaymentAllocation::create(saved.id, invoice_id, balance_used.clone(), now.clone())?;
            allocations.save(&allocation).await?;
            let mut applied = saved;
            applied.apply(balance_used, now)?;
            repository.save(&applied).await?;
        }
        repository.recalculate_status(invoice_id).await?;
        Ok(PaymentResultResponse {
            id: None,
            status: "APPLIED".to_owned(),
            message: "Pago registrado exitosamente".to_owned(),
            requires_validation: true,
        })
    }
}
