use laravel::db::{self, AssertSqlSafe};

use crate::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use crate::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use crate::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_repository_port::CommercialCatalogRepositoryPort;
use crate::features::catalog::products::reporting::domain::ReportError;
use crate::features::catalog::products::reporting::infrastructure::persistence::projections::CommercialCatalogProjection;

pub struct CommercialCatalogRepositoryAdapter;

impl CommercialCatalogRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl CommercialCatalogRepositoryPort for CommercialCatalogRepositoryAdapter {
    async fn find_catalog(
        &self,
        query: &CommercialCatalogQuery,
    ) -> Result<Vec<CommercialCatalogResponse>, ReportError> {
        let search = query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let sql = "SELECT p.id AS product_id, p.name AS product_name, p.code AS sku,
                          p.description AS description, p.photo AS photo,
                          c.id AS category_id, c.name AS category_name,
                          pp.price AS price, pt.name AS price_type_name
                   FROM products p
                   JOIN categories c ON c.id = p.category_id
                   LEFT JOIN product_prices pp ON pp.product_id = p.id AND pp.price_type_id = $3
                   LEFT JOIN price_types pt ON pt.id = pp.price_type_id
                   WHERE ($4::boolean IS NULL OR p.active = $4)
                     AND ($1::text IS NULL OR p.name ILIKE '%' || $1 || '%')
                     AND ($2::uuid IS NULL OR p.category_id = $2)
                   ORDER BY c.name ASC, p.name ASC";
        let connection = db::default_connection()?;
        let rows: Vec<CommercialCatalogProjection> = connection
            .query(AssertSqlSafe(sql))
            .bind(search)
            .bind(query.category_id)
            .bind(query.price_type_id)
            .bind(query.active)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| CommercialCatalogResponse {
                product_id: row.product_id,
                product_name: row.product_name,
                sku: row.sku,
                description: row.description,
                photo: row.photo,
                category_id: row.category_id,
                category_name: row.category_name,
                price: row.price,
                price_type_name: row.price_type_name,
            })
            .collect())
    }
}
