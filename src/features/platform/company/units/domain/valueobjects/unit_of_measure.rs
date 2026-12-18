#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitOfMeasure {
    pub code: &'static str,
    pub label: &'static str,
    pub symbol: &'static str,
    pub kind: &'static str,
    pub allows_decimals: bool,
}

pub const ALL: &[UnitOfMeasure] = &[
    UnitOfMeasure {
        code: "UNIT",
        label: "Unidad",
        symbol: "u",
        kind: "COUNT",
        allows_decimals: false,
    },
    UnitOfMeasure {
        code: "MM",
        label: "Milímetro",
        symbol: "mm",
        kind: "LENGTH",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "CM",
        label: "Centímetro",
        symbol: "cm",
        kind: "LENGTH",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "M",
        label: "Metro",
        symbol: "m",
        kind: "LENGTH",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "KM",
        label: "Kilómetro",
        symbol: "km",
        kind: "LENGTH",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "IN",
        label: "Pulgada",
        symbol: "in",
        kind: "LENGTH",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "FT",
        label: "Pie",
        symbol: "ft",
        kind: "LENGTH",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "YD",
        label: "Yarda",
        symbol: "yd",
        kind: "LENGTH",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "MM2",
        label: "Milímetro cuadrado",
        symbol: "mm²",
        kind: "AREA",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "CM2",
        label: "Centímetro cuadrado",
        symbol: "cm²",
        kind: "AREA",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "M2",
        label: "Metro cuadrado",
        symbol: "m²",
        kind: "AREA",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "KM2",
        label: "Kilómetro cuadrado",
        symbol: "km²",
        kind: "AREA",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "IN2",
        label: "Pulgada cuadrada",
        symbol: "in²",
        kind: "AREA",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "FT2",
        label: "Pie cuadrado",
        symbol: "ft²",
        kind: "AREA",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "YD2",
        label: "Yarda cuadrada",
        symbol: "yd²",
        kind: "AREA",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "ML",
        label: "Mililitro",
        symbol: "ml",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "CL",
        label: "Centilitro",
        symbol: "cl",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "DL",
        label: "Decilitro",
        symbol: "dl",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "L",
        label: "Litro",
        symbol: "L",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "HL",
        label: "Hectolitro",
        symbol: "hl",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "M3",
        label: "Metro cúbico",
        symbol: "m³",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "CM3",
        label: "Centímetro cúbico",
        symbol: "cm³",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "GAL",
        label: "Galón",
        symbol: "gal",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "QT",
        label: "Cuarto",
        symbol: "qt",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "PT",
        label: "Pinta",
        symbol: "pt",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "FLOZ",
        label: "Onza líquida",
        symbol: "fl oz",
        kind: "VOLUME",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "MG",
        label: "Miligramo",
        symbol: "mg",
        kind: "WEIGHT",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "G",
        label: "Gramo",
        symbol: "g",
        kind: "WEIGHT",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "KG",
        label: "Kilogramo",
        symbol: "kg",
        kind: "WEIGHT",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "T",
        label: "Tonelada",
        symbol: "t",
        kind: "WEIGHT",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "OZ",
        label: "Onza",
        symbol: "oz",
        kind: "WEIGHT",
        allows_decimals: true,
    },
    UnitOfMeasure {
        code: "LB",
        label: "Libra",
        symbol: "lb",
        kind: "WEIGHT",
        allows_decimals: true,
    },
];

impl UnitOfMeasure {
    pub fn from_code(code: &str) -> Result<&'static UnitOfMeasure, String> {
        if code.trim().is_empty() {
            return Err("Unit of measure is required".into());
        }
        let normalized = code.trim().to_ascii_uppercase();
        ALL.iter()
            .find(|unit| unit.code == normalized)
            .ok_or_else(|| format!("Unknown unit of measure: {code}"))
    }

    pub fn from_or_none(code: &str) -> Option<&'static UnitOfMeasure> {
        if code.trim().is_empty() {
            return None;
        }
        let normalized = code.trim().to_ascii_uppercase();
        ALL.iter().find(|unit| unit.code == normalized)
    }

    pub fn ordinal(&self) -> usize {
        ALL.iter().position(|unit| unit.code == self.code).unwrap_or(0)
    }
}
