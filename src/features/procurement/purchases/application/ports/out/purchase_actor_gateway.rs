use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Debug, Clone)]
pub struct ActorEntry {
    pub id: Uuid,
    pub name: String,
}

#[allow(async_fn_in_trait)]
pub trait PurchaseActorGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActorEntry>, PurchaseError>;
    async fn matches_password(&self, id: Uuid, password: &str) -> Result<bool, PurchaseError>;
}
