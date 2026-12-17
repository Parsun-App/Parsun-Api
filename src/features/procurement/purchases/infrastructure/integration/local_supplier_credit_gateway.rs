use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::supplier_credit_gateway::SupplierCreditGateway;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Clone, Default)]
pub struct LocalSupplierCreditGateway;

impl LocalSupplierCreditGateway {
    pub fn new() -> Self {
        Self
    }
}

impl SupplierCreditGateway for LocalSupplierCreditGateway {
    async fn is_credit_available(&self, supplier_id: Uuid, amount: f64) -> Result<bool, PurchaseError> {
        let available = self.get_available_credit(supplier_id).await?;
        Ok(available >= amount)
    }

    async fn get_available_credit(&self, supplier_id: Uuid) -> Result<f64, PurchaseError> {
        let limit: Option<f64> = db::query!(
            "SELECT COALESCE(credit_limit, 0)::double precision AS credit_limit
             FROM suppliers WHERE id = {supplier_id}"
        )
        .scalar::<f64>()
        .await?;
        let debt = self.get_total_debt(supplier_id).await?;
        Ok((limit.unwrap_or(0.0) - debt).max(0.0))
    }

    async fn get_total_debt(&self, supplier_id: Uuid) -> Result<f64, PurchaseError> {
        let debt: Option<f64> = db::query!(
            "SELECT COALESCE(SUM(p.subtotal - COALESCE(p.returned_total, 0)
                        - COALESCE(pa.paid, 0)), 0)::double precision AS debt
             FROM purchases p
             LEFT JOIN (
                 SELECT purchase_id, SUM(allocated_amount) AS paid
                 FROM supplier_payment_allocations
                 GROUP BY purchase_id
             ) pa ON pa.purchase_id = p.id
             WHERE p.supplier_id = {supplier_id}
             AND p.status NOT IN ('DRAFT', 'CANCELLED', 'PAID', 'FULLY_RETURNED')
             AND (p.subtotal - COALESCE(p.returned_total, 0) - COALESCE(pa.paid, 0)) > 0"
        )
        .scalar::<f64>()
        .await?;
        Ok(debt.unwrap_or(0.0))
    }

    async fn has_overdue_purchases(&self, supplier_id: Uuid) -> Result<bool, PurchaseError> {
        let count: Option<i64> = db::query!(
            "SELECT COUNT(*) FROM purchases p
             LEFT JOIN (
                 SELECT purchase_id, SUM(allocated_amount) AS paid
                 FROM supplier_payment_allocations
                 GROUP BY purchase_id
             ) pa ON pa.purchase_id = p.id
             WHERE p.supplier_id = {supplier_id}
             AND p.due_date < CURRENT_DATE
             AND p.status NOT IN ('DRAFT', 'CANCELLED', 'PAID', 'FULLY_RETURNED')
             AND (p.subtotal - COALESCE(p.returned_total, 0) - COALESCE(pa.paid, 0)) > 0"
        )
        .scalar::<i64>()
        .await?;
        Ok(count.unwrap_or(0) > 0)
    }
}
