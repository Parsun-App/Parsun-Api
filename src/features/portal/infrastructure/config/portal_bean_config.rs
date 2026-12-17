use crate::features::portal::infrastructure::persistence::adapters::PostgresPortalRepository;

pub fn portal_repository() -> PostgresPortalRepository {
    PostgresPortalRepository::new()
}
