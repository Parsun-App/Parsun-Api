use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CompanySettings {
    pub company_id: Uuid,
    pub units_enabled: bool,
    pub sell_by_lot_enabled: bool,
}

impl CompanySettings {
    pub fn defaults(company_id: Uuid) -> Self {
        Self {
            company_id,
            units_enabled: true,
            sell_by_lot_enabled: true,
        }
    }

    pub fn reconstitute(company_id: Uuid, units_enabled: bool, sell_by_lot_enabled: bool) -> Self {
        Self {
            company_id,
            units_enabled,
            sell_by_lot_enabled,
        }
    }

    pub fn update(&mut self, units_enabled: bool, sell_by_lot_enabled: bool) {
        self.units_enabled = units_enabled;
        self.sell_by_lot_enabled = sell_by_lot_enabled;
    }
}
