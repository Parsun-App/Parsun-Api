use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_balance_response::SupplierBalanceResponse;
use crate::features::finance::treasury::payments::payable::infrastructure::integration::local_supplier_balance_gateway::LocalSupplierBalanceGateway;

pub struct RefundSupplierBalanceUseCase;

impl RefundSupplierBalanceUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        supplier_id: Uuid,
        amount: Decimal,
        notes: Option<String>,
        actor_id: Option<Uuid>,
    ) -> FinanceResult<SupplierBalanceResponse> {
        let description = match notes {
            Some(value) if !value.trim().is_empty() => value,
            _ => "Devolución de saldo a favor de proveedor".to_owned(),
        };
        let snapshot = LocalSupplierBalanceGateway::new()
            .register_transaction(
                supplier_id,
                "REFUND",
                "SUPPLIER_BALANCE",
                None,
                Some(description),
                -amount,
                actor_id,
            )
            .await?;
        Ok(SupplierBalanceResponse {
            supplier_id: snapshot.supplier_id,
            total_balance: snapshot.total_balance.to_f64().unwrap_or(0.0),
            created_at: snapshot.created_at,
            updated_at: snapshot.updated_at,
        })
    }
}
