use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct ProductConfig;

impl ProductConfig {
    pub fn repository() -> PostgresProductRepository {
        PostgresProductRepository::new()
    }
}
