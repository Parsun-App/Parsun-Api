use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::customer_product_context_gateway::CustomerProductContextGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct LocalCustomerProductContextGatewayAdapter {
    repository: PostgresProductRepository,
}

impl LocalCustomerProductContextGatewayAdapter {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl CustomerProductContextGateway for LocalCustomerProductContextGatewayAdapter {
    async fn require_price_type(&self, customer_ids: &[Uuid]) -> Result<Option<Uuid>, ProductError> {
        let Some(customer_id) = customer_ids.first() else {
            return Err(ProductError::CustomerNotFound(
                "Debe indicar al menos un cliente".into(),
            ));
        };
        self.repository.find_customer_price_type(*customer_id).await
    }

    async fn accessible_warehouse_ids(
        &self,
        customer_id: Uuid,
    ) -> Result<HashSet<Uuid>, ProductError> {
        self.repository.accessible_warehouse_ids(customer_id).await
    }
}
