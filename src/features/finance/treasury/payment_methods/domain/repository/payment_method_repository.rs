use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;

#[allow(async_fn_in_trait)]
pub trait PaymentMethodRepository {
    async fn save(&self, payment_method: &PaymentMethod) -> FinanceResult<PaymentMethod>;
    async fn find_by_id(&self, id: Uuid) -> FinanceResult<Option<PaymentMethod>>;
    async fn find_by_code(&self, code: &str) -> FinanceResult<Option<PaymentMethod>>;
    async fn find_max_code_number(&self) -> FinanceResult<Option<i32>>;
    async fn delete(&self, id: Uuid) -> FinanceResult<()>;
    async fn has_associated_records(&self, id: Uuid) -> FinanceResult<bool>;
    async fn list(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> FinanceResult<(Vec<(PaymentMethod, bool)>, i64)>;
}
