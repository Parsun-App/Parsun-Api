#[derive(Debug, Clone)]
pub struct DashboardPeriod {
    pub value: String,
}

impl DashboardPeriod {
    pub fn normalized(value: Option<&str>) -> Self {
        let normalized = value
            .map(|value| value.trim().to_ascii_uppercase())
            .filter(|value| matches!(value.as_str(), "DAY" | "WEEK" | "MONTH" | "YEAR"))
            .unwrap_or_else(|| "MONTH".into());
        Self { value: normalized }
    }
}
