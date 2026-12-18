use uuid::Uuid;

use super::sales_report_query::{SalesReportQuery, TopProductsReportQuery};

#[derive(Debug, Clone)]
pub struct SalesReportFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_ids: Option<Vec<Uuid>>,
    pub limit: Option<i64>,
    pub group_by: Option<String>,
}

impl From<SalesReportQuery> for SalesReportFilter {
    fn from(query: SalesReportQuery) -> Self {
        Self {
            date_from: query.date_from,
            date_to: query.date_to,
            customer_ids: query.customer_ids,
            limit: query.limit,
            group_by: query.group_by,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TopProductsReportFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub category_ids: Option<Vec<Uuid>>,
    pub limit: Option<i64>,
}

impl From<TopProductsReportQuery> for TopProductsReportFilter {
    fn from(query: TopProductsReportQuery) -> Self {
        Self {
            date_from: query.date_from,
            date_to: query.date_to,
            category_ids: query.category_ids,
            limit: query.limit,
        }
    }
}
