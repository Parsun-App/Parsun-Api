use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::entity::InvoiceBalance;

pub struct DebtPaymentPlanService;

impl DebtPaymentPlanService {
    pub fn outstanding(balances: &[InvoiceBalance]) -> Decimal {
        balances
            .iter()
            .map(|balance| balance.remaining_amount.clone())
            .fold(Decimal::from(0), |acc, value| acc + value)
    }

    pub fn plan(balances: &[InvoiceBalance], amount: Decimal) -> Result<Vec<(Uuid, Decimal)>, PortalError> {
        let outstanding = Self::outstanding(balances);
        if amount > outstanding {
            return Err(PortalError::Validation(
                "Payment amount exceeds customer's outstanding debt".into(),
            ));
        }
        let mut remaining = amount;
        let mut plan = Vec::new();
        for balance in balances {
            if remaining <= Decimal::from(0) {
                break;
            }
            if balance.remaining_amount <= Decimal::from(0) {
                continue;
            }
            let allocated = if remaining < balance.remaining_amount {
                remaining.clone()
            } else {
                balance.remaining_amount.clone()
            };
            plan.push((balance.invoice_id, allocated.clone()));
            remaining = remaining - allocated;
        }
        Ok(plan)
    }
}
