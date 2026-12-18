use super::unit_of_measure::{self, UnitOfMeasure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitPreset {
    pub code: &'static str,
    pub label: &'static str,
    pub recommended: &'static [&'static str],
}

pub const ALL: &[UnitPreset] = &[
    UnitPreset {
        code: "RETAIL",
        label: "Comercio / Retail",
        recommended: &["UNIT", "KG", "G", "L", "ML", "M", "CM", "M2"],
    },
    UnitPreset {
        code: "CONSTRUCTION",
        label: "Construcción / Ferretería",
        recommended: &[
            "UNIT", "KG", "G", "L", "ML", "M", "CM", "MM", "M2", "M3", "T", "IN", "FT", "YD",
        ],
    },
    UnitPreset {
        code: "FOOD",
        label: "Alimentos / Abarrotes",
        recommended: &["UNIT", "KG", "G", "L", "ML", "LB", "OZ", "GAL"],
    },
    UnitPreset {
        code: "TEXTILE",
        label: "Textil / Confección",
        recommended: &["UNIT", "M", "CM", "MM", "M2", "KG", "G", "YD", "IN", "FT"],
    },
    UnitPreset {
        code: "PHARMA",
        label: "Farmacia / Química",
        recommended: &["UNIT", "MG", "G", "KG", "ML", "L", "OZ"],
    },
    UnitPreset {
        code: "INDUSTRIAL",
        label: "Metalmecánica / Industrial",
        recommended: &["UNIT", "KG", "G", "T", "M", "CM", "MM", "M2", "M3", "L", "ML"],
    },
    UnitPreset {
        code: "AGRO",
        label: "Agro / Granos",
        recommended: &["KG", "G", "T", "LB", "OZ", "L", "ML"],
    },
    UnitPreset {
        code: "FUEL",
        label: "Lubricantes / Combustibles",
        recommended: &["L", "ML", "GAL", "QT", "PT", "FLOZ"],
    },
    UnitPreset {
        code: "OFFICE",
        label: "Papelería / Oficina",
        recommended: &["UNIT", "KG", "G", "M", "CM"],
    },
    UnitPreset {
        code: "CUSTOM",
        label: "Personalizado",
        recommended: &["UNIT"],
    },
];

impl UnitPreset {
    pub fn from_code(code: &str) -> Result<&'static UnitPreset, String> {
        if code.trim().is_empty() {
            return Err("Unit preset is required".into());
        }
        let normalized = code.trim().to_ascii_uppercase();
        ALL.iter()
            .find(|preset| preset.code == normalized)
            .ok_or_else(|| format!("Unknown unit preset: {code}"))
    }

    pub fn from_or_none(code: &str) -> Option<&'static UnitPreset> {
        if code.trim().is_empty() {
            return None;
        }
        let normalized = code.trim().to_ascii_uppercase();
        ALL.iter().find(|preset| preset.code == normalized)
    }

    pub fn recommended_units(&self) -> Vec<&'static UnitOfMeasure> {
        self.recommended
            .iter()
            .filter_map(|code| unit_of_measure::ALL.iter().find(|unit| unit.code == *code))
            .collect()
    }
}
