use uuid::Uuid;

use crate::features::platform::company::units::domain::valueobjects::unit_of_measure::{self, UnitOfMeasure};
use crate::features::platform::company::units::domain::valueobjects::unit_preset::{self, UnitPreset};

#[derive(Debug, Clone)]
pub struct CompanyUnitSettings {
    pub company_id: Uuid,
    pub preset: &'static UnitPreset,
    pub enabled_units: Vec<&'static UnitOfMeasure>,
}

impl CompanyUnitSettings {
    pub fn defaults(company_id: Uuid) -> Self {
        let preset = unit_preset::ALL
            .iter()
            .find(|preset| preset.code == "RETAIL")
            .unwrap_or(&unit_preset::ALL[0]);
        Self {
            company_id,
            preset,
            enabled_units: preset.recommended_units(),
        }
    }

    pub fn reconstitute(
        company_id: Uuid,
        preset: &'static UnitPreset,
        enabled_units: Vec<&'static UnitOfMeasure>,
    ) -> Self {
        Self {
            company_id,
            preset,
            enabled_units: normalize(enabled_units),
        }
    }

    pub fn update(&mut self, preset: &'static UnitPreset, units: Vec<&'static UnitOfMeasure>) {
        self.preset = preset;
        let effective = if units.is_empty() {
            preset.recommended_units()
        } else {
            units
        };
        self.enabled_units = normalize(effective);
    }
}

pub fn normalize(units: Vec<&'static UnitOfMeasure>) -> Vec<&'static UnitOfMeasure> {
    let mut result: Vec<&'static UnitOfMeasure> = Vec::new();
    for unit in units {
        if !result.iter().any(|existing| existing.code == unit.code) {
            result.push(unit);
        }
    }
    let unit = unit_of_measure::ALL
        .iter()
        .find(|unit| unit.code == "UNIT")
        .unwrap_or(&unit_of_measure::ALL[0]);
    if !result.iter().any(|existing| existing.code == unit.code) {
        result.push(unit);
    }
    result
}
