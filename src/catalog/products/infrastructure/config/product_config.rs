use crate::catalog::products::infrastructure::persistence::adapters::JpaProductRepository;

pub struct ProductConfig;

impl ProductConfig {
    pub fn repository() -> JpaProductRepository {
        JpaProductRepository::new()
    }
}
