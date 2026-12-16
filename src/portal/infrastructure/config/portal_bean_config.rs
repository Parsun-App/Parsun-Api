use crate::portal::infrastructure::persistence::adapters::PostgresPortalRepository;

pub fn portal_repository() -> PostgresPortalRepository {
    PostgresPortalRepository::new()
}
