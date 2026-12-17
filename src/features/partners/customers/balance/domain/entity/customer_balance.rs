use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum BalanceError {
    #[error("Customer balance not found for customer id: {0}")]
    NotFound(Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for BalanceError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerBalance {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub total_balance: Decimal,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl CustomerBalance {
    pub fn create(customer_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            customer_id,
            total_balance: Decimal::from(0i64),
            created_at: None,
            updated_at: None,
        }
    }

    pub fn reconstitute(
        id: Uuid,
        customer_id: Uuid,
        total_balance: Decimal,
        created_at: Option<String>,
        updated_at: Option<String>,
    ) -> Self {
        Self {
            id,
            customer_id,
            total_balance,
            created_at,
            updated_at,
        }
    }

    pub fn add_to_balance(&mut self, amount: &Decimal) -> Result<(), BalanceError> {
        if *amount <= Decimal::from(0i64) {
            return Err(BalanceError::Validation(
                "Amount must be greater than zero".into(),
            ));
        }
        self.total_balance = self.total_balance.clone() + amount.clone();
        Ok(())
    }

    pub fn consume_from_balance(&mut self, amount: &Decimal) -> Result<(), BalanceError> {
        if *amount <= Decimal::from(0i64) {
            return Err(BalanceError::Validation(
                "Amount must be greater than zero".into(),
            ));
        }
        if *amount > self.total_balance {
            return Err(BalanceError::Validation(
                "Amount exceeds current balance".into(),
            ));
        }
        self.total_balance = self.total_balance.clone() - amount.clone();
        Ok(())
    }
}
