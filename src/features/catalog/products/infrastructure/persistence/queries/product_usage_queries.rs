use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

pub struct ProductUsageQueries;

impl ProductUsageQueries {
    pub async fn count_active_products_by_category(&self, category_id: Uuid) -> Result<i64, ProductError> {
        let count: i64 =
            laravel::db::query!("SELECT COUNT(*) FROM products WHERE category_id = {category_id} AND active = true")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
        Ok(count)
    }

    pub async fn is_price_type_in_use(&self, price_type_id: Uuid) -> Result<bool, ProductError> {
        let count: i64 =
            laravel::db::query!("SELECT COUNT(*) FROM product_prices WHERE price_type_id = {price_type_id}")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
        Ok(count > 0)
    }
}
