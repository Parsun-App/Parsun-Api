use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StockMovementGroupBy {
    None,
    Product,
    Warehouse,
    MovementType,
}

impl StockMovementGroupBy {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "NONE" => Some(Self::None),
            "PRODUCT" => Some(Self::Product),
            "WAREHOUSE" => Some(Self::Warehouse),
            "MOVEMENT_TYPE" => Some(Self::MovementType),
            _ => None,
        }
    }
}
