#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LotType {
    Box,
    Bag,
    Pack,
    Sack,
    Case,
    Roll,
    Pallet,
    Container,
    Dozen,
    Pair,
    Other,
}

impl LotType {
    pub fn from_code(code: &str) -> Result<Self, String> {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            return Err("Lot type is required".into());
        }
        Self::from_or_null(Some(trimmed)).ok_or_else(|| format!("Unknown lot type: {code}"))
    }

    pub fn from_or_null(code: Option<&str>) -> Option<Self> {
        let code = code?.trim();
        if code.is_empty() {
            return None;
        }
        match code.to_uppercase().as_str() {
            "BOX" => Some(Self::Box),
            "BAG" => Some(Self::Bag),
            "PACK" => Some(Self::Pack),
            "SACK" => Some(Self::Sack),
            "CASE" => Some(Self::Case),
            "ROLL" => Some(Self::Roll),
            "PALLET" => Some(Self::Pallet),
            "CONTAINER" => Some(Self::Container),
            "DOZEN" => Some(Self::Dozen),
            "PAIR" => Some(Self::Pair),
            "OTHER" => Some(Self::Other),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Box => "BOX",
            Self::Bag => "BAG",
            Self::Pack => "PACK",
            Self::Sack => "SACK",
            Self::Case => "CASE",
            Self::Roll => "ROLL",
            Self::Pallet => "PALLET",
            Self::Container => "CONTAINER",
            Self::Dozen => "DOZEN",
            Self::Pair => "PAIR",
            Self::Other => "OTHER",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "Caja",
            Self::Bag => "Bolsa",
            Self::Pack => "Bulto",
            Self::Sack => "Saco",
            Self::Case => "Caja máster",
            Self::Roll => "Rollo",
            Self::Pallet => "Pallet",
            Self::Container => "Contenedor",
            Self::Dozen => "Docena",
            Self::Pair => "Par",
            Self::Other => "Otro",
        }
    }
}
