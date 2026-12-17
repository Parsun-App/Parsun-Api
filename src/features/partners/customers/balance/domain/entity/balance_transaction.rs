use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceTransaction {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub kind: BalanceType,
    pub amount: Decimal,
    pub reference_type: BalanceType,
    pub reference_id: Option<Uuid>,
    pub number: Option<String>,
    pub reference_number: Option<String>,
    pub created_by: Uuid,
    pub created_at: Option<String>,
}

impl BalanceTransaction {
    pub fn create(
        customer_id: Uuid,
        kind: BalanceType,
        amount: Decimal,
        reference_type: BalanceType,
        reference_id: Option<Uuid>,
        number: Option<String>,
        reference_number: Option<String>,
        created_by: Uuid,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            customer_id,
            kind,
            amount,
            reference_type,
            reference_id,
            number,
            reference_number,
            created_by,
            created_at: None,
        }
    }

    pub fn reconstitute(
        id: Uuid,
        customer_id: Uuid,
        kind: BalanceType,
        amount: Decimal,
        reference_type: BalanceType,
        reference_id: Option<Uuid>,
        number: Option<String>,
        reference_number: Option<String>,
        created_by: Uuid,
        created_at: Option<String>,
    ) -> Self {
        Self {
            id,
            customer_id,
            kind,
            amount,
            reference_type,
            reference_id,
            number,
            reference_number,
            created_by,
            created_at,
        }
    }
}
