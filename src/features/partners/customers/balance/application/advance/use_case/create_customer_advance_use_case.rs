use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::application::add::use_case::add_to_customer_balance_use_case::AddToCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use crate::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;
use crate::features::portal::application::operations::use_case::payment_support::{CreatePaymentInput, CreatePaymentSplitInput, create_payment};
use crate::features::portal::infrastructure::config::portal_bean_config::portal_repository;
use crate::features::portal::application::domain::repository::{PaymentRepository, PortalRepository};
use laravel::db;

pub struct CreateCustomerAdvanceUseCase<R: CustomerBalanceRepository> {
    add_to_balance: AddToCustomerBalanceUseCase<R>,
}

impl<R: CustomerBalanceRepository> CreateCustomerAdvanceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self {
            add_to_balance: AddToCustomerBalanceUseCase::new(repository),
        }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        amount: Decimal,
        _payment_method_id: Option<Uuid>,
        notes: Option<String>,
        user_id: Uuid,
    ) -> Result<CustomerBalanceResponse, BalanceError> {
        let description = match notes {
            Some(value) if !value.trim().is_empty() => value,
            _ => "Anticipo de cliente".to_owned(),
        };
        let mutation = self
            .add_to_balance
            .execute_with_transaction(
                customer_id,
                BalanceType::Advanced,
                amount,
                BalanceType::Advanced,
                None,
                Some(description),
                None,
                user_id,
            )
            .await?;
        Ok(mutation.balance)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn execute_with_splits(
        &self,
        customer_id: Uuid,
        amount: Decimal,
        splits: Vec<CreatePaymentSplitInput>,
        payment_date: Option<String>,
        reference_number: Option<String>,
        voucher_path: Option<String>,
        notes: Option<String>,
        user_id: Uuid,
    ) -> Result<CustomerBalanceResponse, BalanceError> {
        if splits.is_empty() {
            return Err(BalanceError::Validation("Debe agregar al menos una forma de pago".into()));
        }
        let split_total = splits
            .iter()
            .map(|split| split.amount.clone())
            .fold(Decimal::from(0i64), |acc, value| acc + value);
        if split_total != amount {
            return Err(BalanceError::Validation(
                "La suma de las formas de pago debe ser igual al monto del anticipo".into(),
            ));
        }
        let date = match payment_date {
            Some(value) if !value.trim().is_empty() => value.trim().to_owned(),
            _ => {
                let today: Option<String> = db::query!("SELECT CURRENT_DATE::text AS today")
                    .scalar::<String>()
                    .await?;
                today.unwrap_or_else(|| "2026-01-01".into())
            }
        };
        let repository = portal_repository();
        let year = crate::features::portal::application::operations::use_case::line_support::current_year();
        let sequence = repository
            .next_payment_number(year, &date)
            .await
            .map_err(|error| BalanceError::Infrastructure(error.to_string()))?;
        let payment_number = format!("PAY-{year}-{sequence:04}");
        let first_method = splits.iter().find_map(|split| split.payment_method_id);
        let first_reference = reference_number.or_else(|| {
            splits.iter().find_map(|split| split.reference_number.clone())
        });
        let first_voucher = voucher_path.or_else(|| {
            splits.iter().find_map(|split| split.voucher_path.clone())
        });
        let notes_value = notes
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Anticipo de cliente".to_owned());
        let payment = create_payment(
            &repository,
            customer_id,
            CreatePaymentInput {
                status: "APPLIED".into(),
                amount: amount.clone(),
                balance_amount: Decimal::from(0i64),
                payment_method_id: first_method,
                reference_number: first_reference,
                payment_date: Some(date),
                notes: Some(notes_value.clone()),
                target_invoice_id: None,
                target_order_id: None,
                voucher_path: first_voucher,
                splits,
                allow_no_target: true,
                is_advance: true,
            },
        )
        .await
        .map_err(|error| BalanceError::Infrastructure(error.to_string()))?;
        let mutation = self
            .add_to_balance
            .execute_with_transaction(
                customer_id,
                BalanceType::Advanced,
                amount,
                BalanceType::Advanced,
                Some(payment.id),
                Some(payment.payment_number),
                Some(notes_value),
                user_id,
            )
            .await?;
        let _ = payment_number;
        Ok(mutation.balance)
    }
}
