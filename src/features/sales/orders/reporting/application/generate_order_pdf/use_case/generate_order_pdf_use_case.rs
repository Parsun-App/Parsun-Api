use uuid::Uuid;

#[allow(async_fn_in_trait)]
pub trait GenerateOrderPdfUseCase {
    async fn execute(&self, id: Uuid) -> laravel::Result<Option<Vec<u8>>>;
}
