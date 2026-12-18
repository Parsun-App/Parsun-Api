use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListProductsQuery {
    pub customer_id: Option<Uuid>,
    pub customer_ids: Option<String>,
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub composite: Option<bool>,
    pub low_stock: Option<bool>,
    pub with_stock: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

impl ListProductsQuery {
    pub fn transaction_customer_ids(&self) -> Result<Option<Vec<Uuid>>, ProductError> {
        let Some(customer_id) = self.customer_id else {
            return Ok(None);
        };
        let ids = match self
            .customer_ids
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(raw) => raw
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(Uuid::parse_str)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| ProductError::Validation("Invalid customer ids".into()))?,
            None => vec![customer_id],
        };
        Ok(Some(ids))
    }
}
