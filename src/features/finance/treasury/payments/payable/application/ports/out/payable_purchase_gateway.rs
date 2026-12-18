use laravel::numeric::Decimal;
use uuid::Uuid;

pub struct PayablePurchase {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub subtotal: Decimal,
    pub returned_total: Option<Decimal>,
}

impl PayablePurchase {
    pub fn balance_total(&self) -> Decimal {
        let returned = self.returned_total.clone().unwrap_or_else(|| Decimal::from(0));
        let balance = self.subtotal.clone() - returned;
        if balance < Decimal::from(0) {
            Decimal::from(0)
        } else {
            balance
        }
    }
}
