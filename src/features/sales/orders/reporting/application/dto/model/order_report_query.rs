use laravel::prelude::*;
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct OrdersReportPdfQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct OrderReportFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub status: Option<String>,
}

impl From<OrdersReportPdfQuery> for OrderReportFilter {
    fn from(query: OrdersReportPdfQuery) -> Self {
        Self {
            date_from: query.date_from,
            date_to: query.date_to,
            customer_id: query.customer_id,
            status: query.status,
        }
    }
}
