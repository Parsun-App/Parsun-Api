use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StockOverviewGroupBy {
    None,
    Product,
    Warehouse,
}

impl StockOverviewGroupBy {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "NONE" => Some(Self::None),
            "PRODUCT" => Some(Self::Product),
            "WAREHOUSE" => Some(Self::Warehouse),
            _ => None,
        }
    }
}
