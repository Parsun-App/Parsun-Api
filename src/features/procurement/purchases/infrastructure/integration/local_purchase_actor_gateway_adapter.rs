use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::purchase_actor_gateway::{
    ActorEntry, PurchaseActorGateway,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Clone, Default)]
pub struct LocalPurchaseActorGatewayAdapter;

impl LocalPurchaseActorGatewayAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl PurchaseActorGateway for LocalPurchaseActorGatewayAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActorEntry>, PurchaseError> {
        #[derive(Debug, db::FromRow)]
        struct UserRow {
            id: Uuid,
            user_name: String,
        }
        let row: Option<UserRow> = db::query!("SELECT id, user_name FROM users WHERE id = {id}")
            .select_one_as()
            .await?;
        Ok(row.map(|row| ActorEntry {
            id: row.id,
            name: row.user_name,
        }))
    }

    async fn matches_password(&self, id: Uuid, password: &str) -> Result<bool, PurchaseError> {
        #[derive(Debug, db::FromRow)]
        struct CredentialsRow {
            password_hash: String,
        }
        let row: Option<CredentialsRow> =
            db::query!("SELECT password_hash FROM users WHERE id = {id}")
                .select_one_as()
                .await?;
        let Some(row) = row else {
            return Err(PurchaseError::Validation("Usuario no encontrado".into()));
        };
        Ok(laravel::hash::check(password, &row.password_hash).await)
    }
}
