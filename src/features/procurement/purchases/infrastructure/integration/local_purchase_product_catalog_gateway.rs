use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::purchase_product_catalog_gateway::{
    ProductCatalogEntry, PurchaseProductCatalogGateway,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::shared::dto::PageResponse;

#[derive(Clone, Default)]
pub struct LocalPurchaseProductCatalogGateway;

impl LocalPurchaseProductCatalogGateway {
    pub fn new() -> Self {
        Self
    }
}

impl PurchaseProductCatalogGateway for LocalPurchaseProductCatalogGateway {
    async fn find(
        &self,
        search: Option<&str>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<ProductCatalogEntry>, PurchaseError> {
        let pattern = search
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", value.to_lowercase()));
        let connection = db::default_connection()?;
        let where_clause = "WHERE ($1::text IS NULL OR p.name ILIKE $1::text OR p.code ILIKE $1::text)
                            AND ($2::uuid IS NULL OR p.category_id = $2::uuid)";
        let count_sql = format!("SELECT COUNT(*) FROM products p {where_clause}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(pattern.clone())
            .bind(category_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        #[derive(Debug, db::FromRow)]
        struct ProductCatalogRow {
            id: Uuid,
            code: String,
            name: String,
            category_id: Uuid,
            category_name: Option<String>,
            active: bool,
            purchase_price: Option<f64>,
            base_unit: String,
            sell_by_lot: bool,
            lot_type: Option<String>,
            units_per_lot: Option<i32>,
        }
        let rows_sql = format!(
            "SELECT p.id, p.code, p.name, p.category_id, c.name AS category_name,
                    p.active, p.purchase_price::double precision AS purchase_price,
                    COALESCE(p.base_unit, 'UNIT') AS base_unit,
                    p.sell_by_lot, p.lot_type, p.units_per_lot
             FROM products p
             LEFT JOIN categories c ON c.id = p.category_id
             {where_clause}
             ORDER BY CASE WHEN $1::text IS NOT NULL AND (p.name ILIKE substring($1::text from 2) OR p.code ILIKE substring($1::text from 2)) THEN 0 ELSE 1 END,
                 p.name ASC
             LIMIT $3 OFFSET $4"
        );
        let rows: Vec<ProductCatalogRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(pattern)
            .bind(category_id)
            .bind(size)
            .bind(page * size)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| ProductCatalogEntry {
                id: row.id,
                code: row.code,
                name: row.name,
                category_id: row.category_id,
                category_name: row.category_name.unwrap_or_default(),
                active: row.active,
                purchase_price: row.purchase_price,
                base_unit: row.base_unit,
                sell_by_lot: row.sell_by_lot,
                lot_type: row.lot_type,
                units_per_lot: row.units_per_lot,
            })
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
