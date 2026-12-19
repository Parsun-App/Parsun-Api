use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;

#[derive(Debug, Clone)]
pub struct StockOverviewFilter {
    pub warehouse_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub in_stock_only: bool,
    pub search: String,
    pub page: i64,
    pub size: i64,
    pub group_by: StockOverviewGroupBy,
}

impl StockOverviewFilter {
    pub fn new(
        warehouse_id: Option<Uuid>,
        category_id: Option<Uuid>,
        search: Option<String>,
        page: i64,
        size: i64,
        group_by: StockOverviewGroupBy,
    ) -> Result<Self, StockError> {
        if page < 0 {
            return Err(StockError::Validation("Page must be zero or greater".into()));
        }
        if !(1..=200).contains(&size) {
            return Err(StockError::Validation("Size must be between 1 and 200".into()));
        }
        let search = search.unwrap_or_default().trim().to_owned();
        if search.chars().count() > 200 {
            return Err(StockError::Validation("Search must not exceed 200 characters".into()));
        }
        Ok(Self {
            warehouse_id,
            category_id,
            product_id: None,
            in_stock_only: false,
            search,
            page,
            size,
            group_by,
        })
    }

    pub fn with_product_id(mut self, product_id: Option<Uuid>) -> Self {
        self.product_id = product_id;
        self
    }

    pub fn with_in_stock_only(mut self, in_stock_only: bool) -> Self {
        self.in_stock_only = in_stock_only;
        self
    }
}
