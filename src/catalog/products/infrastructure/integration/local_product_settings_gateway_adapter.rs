use crate::catalog::products::application::ports::r#out::product_settings_gateway::ProductSettingsGateway;
use crate::catalog::products::domain::exceptions::ProductError;
use crate::catalog::products::domain::repository::ProductRepository;
use crate::catalog::products::infrastructure::persistence::adapters::JpaProductRepository;

pub struct LocalProductSettingsGatewayAdapter {
    repository: JpaProductRepository,
}

impl LocalProductSettingsGatewayAdapter {
    pub fn new(repository: JpaProductRepository) -> Self {
        Self { repository }
    }
}

impl ProductSettingsGateway for LocalProductSettingsGatewayAdapter {
    async fn units_enabled(&self) -> Result<bool, ProductError> {
        self.repository.company_units_enabled().await
    }

    async fn is_unit_enabled(&self, unit: &str) -> Result<bool, ProductError> {
        self.repository.is_unit_enabled(unit).await
    }

    async fn sell_by_lot_enabled(&self) -> Result<bool, ProductError> {
        self.repository.company_sell_by_lot_enabled().await
    }
}
