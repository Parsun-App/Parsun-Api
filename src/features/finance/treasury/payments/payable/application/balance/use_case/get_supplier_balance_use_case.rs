use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_balance_response::SupplierBalanceResponse;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_balance_transaction_response::SupplierBalanceTransactionResponse;
use crate::features::finance::treasury::payments::payable::infrastructure::integration::local_supplier_balance_gateway::LocalSupplierBalanceGateway;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct TransactionsQuery {
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub struct GetSupplierBalanceUseCase;

impl GetSupplierBalanceUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, supplier_id: Uuid) -> FinanceResult<SupplierBalanceResponse> {
        let snapshot = LocalSupplierBalanceGateway::new().get_snapshot(supplier_id).await?;
        Ok(SupplierBalanceResponse {
            supplier_id: snapshot.supplier_id,
            total_balance: snapshot.total_balance.to_f64().unwrap_or(0.0),
            created_at: snapshot.created_at,
            updated_at: snapshot.updated_at,
        })
    }

    pub async fn transactions(
        &self,
        supplier_id: Uuid,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<SupplierBalanceTransactionResponse>> {
        let result = LocalSupplierBalanceGateway::new()
            .find_transactions(supplier_id, page, size)
            .await?;
        let content = result
            .content
            .into_iter()
            .map(|item| SupplierBalanceTransactionResponse {
                id: item.id,
                supplier_id,
                tx_type: item.type_value,
                amount: item.amount.to_f64().unwrap_or(0.0),
                reference_type: item.reference_type,
                reference_id: item.reference_id,
                number: item.number,
                reference_number: item.reference_number,
                created_by: item.created_by,
                created_at: item.created_at,
            })
            .collect();
        Ok(PageResponse::new(
            content,
            result.total_elements,
            result.size,
            result.number,
        ))
    }
}
