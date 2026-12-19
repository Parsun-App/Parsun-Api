use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use crate::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use crate::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_repository_port::CommercialCatalogRepositoryPort;
use crate::features::catalog::products::reporting::domain::ReportError;
use crate::features::catalog::products::reporting::infrastructure::persistence::projections::CommercialCatalogProjection;

enum Bind {
    Text(String),
    UuidOpt(Option<Uuid>),
    Uuid(Uuid),
    Bool(bool),
}

macro_rules! apply_binds {
    ($query:expr, $binds:expr) => {{
        let mut query = $query;
        for bind in $binds {
            query = match bind {
                Bind::Text(value) => query.bind(value),
                Bind::UuidOpt(value) => query.bind(value),
                Bind::Uuid(value) => query.bind(value),
                Bind::Bool(value) => query.bind(value),
            };
        }
        query
    }};
}

fn push_in_clause(sql: &mut String, prefix: &str, ids: &[Uuid], binds: &mut Vec<Bind>, next_placeholder: &mut usize) {
    sql.push_str(prefix);
    for (index, id) in ids.iter().enumerate() {
        if index > 0 {
            sql.push_str(", ");
        }
        sql.push_str(&format!("${}", *next_placeholder));
        *next_placeholder += 1;
        binds.push(Bind::Uuid(*id));
    }
    sql.push(')');
}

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
        let mut category_ids = Vec::new();
        if let Some(category_id) = query.category_id {
            category_ids.push(category_id);
        }
        for category_id in query.category_ids.clone().unwrap_or_default() {
            if !category_ids.contains(&category_id) {
                category_ids.push(category_id);
            }
        }
        let warehouse_ids = query.warehouse_ids.clone().unwrap_or_default();
        let mut sql = String::from(
            "SELECT p.id AS product_id, p.name AS product_name, p.code AS sku,
                    p.description AS description, p.photo AS photo,
                    c.id AS category_id, c.name AS category_name,
                    p.base_unit AS base_unit,
                    pp.price AS price, pt.name AS price_type_name,
                    stock.stock AS stock
             FROM products p
             JOIN categories c ON c.id = p.category_id
             LEFT JOIN product_prices pp ON pp.product_id = p.id AND pp.price_type_id = $1
             LEFT JOIN price_types pt ON pt.id = pp.price_type_id
             LEFT JOIN LATERAL (
                 SELECT COALESCE(SUM(ws.quantity), 0)::float8 AS stock
                 FROM warehouse_stock ws
                 WHERE ws.product_id = p.id",
        );
        let mut binds = vec![Bind::UuidOpt(query.price_type_id)];
        let mut next = 2usize;
        if !warehouse_ids.is_empty() {
            push_in_clause(
                &mut sql,
                " AND ws.warehouse_id IN (",
                &warehouse_ids,
                &mut binds,
                &mut next,
            );
        }
        sql.push_str(") stock ON TRUE WHERE 1 = 1");
        let mut search_order = String::new();
        if let Some(search) = search {
            sql.push_str(&format!(" AND p.name ILIKE '%' || ${next} || '%'"));
            search_order = format!("CASE WHEN p.name ILIKE ${next} || '%' THEN 0 ELSE 1 END, ");
            next += 1;
            binds.push(Bind::Text(search));
        }
        if !category_ids.is_empty() {
            push_in_clause(
                &mut sql,
                " AND p.category_id IN (",
                &category_ids,
                &mut binds,
                &mut next,
            );
        }
        if let Some(active) = query.active {
            sql.push_str(&format!(" AND p.active = ${next}"));
            binds.push(Bind::Bool(active));
        }
        if query.show_stock.unwrap_or(false) {
            sql.push_str(" AND stock.stock > 0");
        }
        sql.push_str(&format!(" ORDER BY {search_order}c.name ASC, p.name ASC"));
        let connection = db::default_connection()?;
        let rows_query = apply_binds!(connection.query(AssertSqlSafe(sql)), binds);
        let rows: Vec<CommercialCatalogProjection> = rows_query.select_as().await?;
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
                base_unit: row.base_unit,
                price: row.price,
                price_type_name: row.price_type_name,
                stock: Some(row.stock),
            })
            .collect())
    }
}
