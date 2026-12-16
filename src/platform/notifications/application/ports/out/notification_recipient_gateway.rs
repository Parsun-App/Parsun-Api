use uuid::Uuid;

#[allow(async_fn_in_trait)]
pub trait NotificationRecipientGateway {
    async fn find_all_user_ids(&self) -> laravel::Result<Vec<Uuid>>;
}
