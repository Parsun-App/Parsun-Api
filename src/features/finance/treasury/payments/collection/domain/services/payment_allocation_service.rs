use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::domain::valueobjects::invoice_remaining_balance::InvoiceRemainingBalance;

#[derive(Debug, Clone)]
pub struct AllocationPlan {
    pub invoice_id: Uuid,
    pub amount: Decimal,
}

pub struct PaymentAllocationService;

impl PaymentAllocationService {
    pub fn plan_oldest_first(
        invoices_oldest_first: &[InvoiceRemainingBalance],
        amount_to_allocate: Decimal,
    ) -> Vec<AllocationPlan> {
        let mut plans = Vec::new();
        let mut remaining = amount_to_allocate;
        for invoice in invoices_oldest_first {
            if remaining <= Decimal::from(0) {
                break;
            }
            if invoice.remaining_amount <= Decimal::from(0) {
                continue;
            }
            let allocated_amount = if remaining < invoice.remaining_amount {
                remaining.clone()
            } else {
                invoice.remaining_amount.clone()
            };
            plans.push(AllocationPlan {
                invoice_id: invoice.invoice_id,
                amount: allocated_amount.clone(),
            });
            remaining = remaining - allocated_amount;
        }
        plans
    }
}
