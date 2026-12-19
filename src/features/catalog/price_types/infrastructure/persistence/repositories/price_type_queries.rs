use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::domain::entity::PriceType;
use crate::features::catalog::price_types::infrastructure::persistence::entities::PriceTypeEntity;

#[derive(Debug, db::FromRow)]
pub struct PriceTypeListRow {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub deletable: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Default)]
pub struct PriceTypeQueries;

impl PriceTypeQueries {
    pub fn new() -> Self {
        Self
    }

    pub async fn exists_by_name(&self, name: &str) -> Result<bool, PriceTypeError> {
        let count: i64 = db::query!("SELECT COUNT(*) FROM price_types WHERE lower(name) = lower({name})")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, PriceTypeError> {
        let count: i64 =
            db::query!("SELECT COUNT(*) FROM price_types WHERE lower(name) = lower({name}) AND id <> {exclude}")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceTypeEntity>, PriceTypeError> {
        let row: Option<PriceTypeEntity> = db::query!(
            "SELECT pt.id, pt.name, pt.description, pt.active,
                    to_char(pt.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(pt.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM price_types pt WHERE pt.id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row)
    }

    pub async fn insert(&self, price_type: &PriceType) -> Result<PriceTypeEntity, PriceTypeError> {
        let id = price_type.id();
        let name = price_type.name();
        let description = price_type.description();
        let row: Option<PriceTypeEntity> = db::query!(
            "INSERT INTO price_types (id, name, description, active, created_at, updated_at)
             VALUES ({id}, {name}, {description}, true, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             RETURNING id, name, description, active,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .insert_returning_as()
        .await?;
        row.ok_or_else(|| PriceTypeError::Infrastructure("Unable to create price type".into()))
    }

    pub async fn update(&self, price_type: &PriceType) -> Result<PriceTypeEntity, PriceTypeError> {
        let id = price_type.id();
        let name = price_type.name();
        let description = price_type.description();
        let active = price_type.active();
        let row: Option<PriceTypeEntity> = db::query!(
            "UPDATE price_types
             SET name = {name}, description = {description}, active = {active}, updated_at = CURRENT_TIMESTAMP
             WHERE id = {id}
             RETURNING id, name, description, active,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .update_returning_as()
        .await?;
        row.ok_or(PriceTypeError::NotFound(id))
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), PriceTypeError> {
        db::query!("DELETE FROM price_types WHERE id = {id}").delete().await?;
        Ok(())
    }

    pub async fn is_in_use(&self, id: Uuid) -> Result<bool, PriceTypeError> {
        let count: i64 = db::query!(
            "SELECT (SELECT COUNT(*) FROM product_prices WHERE price_type_id = {id})
                  + (SELECT COUNT(*) FROM customers WHERE price_type_id = {id})"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<PriceTypeListRow>, i64), PriceTypeError> {
        let search = search.map(str::to_owned);
        let search_order = if search.is_some() {
            "CASE WHEN pt.name ILIKE $1 || '%' THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let mut where_sql = String::from(
            "WHERE ($1::text IS NULL OR pt.name ILIKE '%' || $1 || '%') AND ($2::boolean IS NULL OR pt.active = $2)",
        );
        if delete_only {
            where_sql.push_str(
                " AND NOT EXISTS (SELECT 1 FROM product_prices pp WHERE pp.price_type_id = pt.id)
                  AND NOT EXISTS (SELECT 1 FROM customers c WHERE c.price_type_id = pt.id)",
            );
        }
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM price_types pt {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(active)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let rows_sql = format!(
            "SELECT pt.id, pt.name, pt.description, pt.active,
                    (NOT EXISTS (SELECT 1 FROM product_prices pp WHERE pp.price_type_id = pt.id)
                     AND NOT EXISTS (SELECT 1 FROM customers c WHERE c.price_type_id = pt.id)) AS deletable,
                    to_char(pt.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(pt.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM price_types pt {where_sql} ORDER BY {search_order}{order} LIMIT $3 OFFSET $4"
        );
        let rows: Vec<PriceTypeListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(active)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        Ok((rows, total))
    }
}
