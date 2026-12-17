use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait ProductSettingsGateway {
    async fn units_enabled(&self) -> Result<bool, ProductError>;
    async fn is_unit_enabled(&self, unit: &str) -> Result<bool, ProductError>;
    async fn sell_by_lot_enabled(&self) -> Result<bool, ProductError>;
}
